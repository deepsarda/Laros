//! What an error calls the code around the thing that's refused: "A handler", "The function for `filter`".

use laros_base::{ItemKind, Name};
use laros_diagnostics::{Arg, NoteId};
use laros_hir::visit::{BodyVisitor, walk_expr};
use laros_hir::{Body, CallArg, Expr, ExprId, KeptAs, StdId, Stmt, ValueKind};

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, LinkEnd, LinkKind, NodeId, NodeKind, Origin, ValueNode,
};
use crate::contexts::Context;

use super::CodeOf;

/// The code around something that's refused.
pub(super) enum Around {
    Markup,
    /// A function that only answers a question, like the test of a `filter`.
    Question(Arg),
    /// The start of a value of the component.
    Value(Arg),
    Code(NoteId),
}

impl Around {
    /// What stands around `node` of the declaration with the code `code`, and runs in `context`.
    pub(super) fn of(code: &CodeOf, node: &NodeId, context: Context) -> Self {
        let item = &node.body.item;
        match node.body.place {
            BodyPlace::Root if item.kind == ItemKind::Constant => Self::Code(NoteId::TopConstant),
            BodyPlace::Root if item.container.is_some() && context == Context::Pure => {
                Self::Question(NoteId::ValidateMethod.into())
            }
            BodyPlace::Root | BodyPlace::AfterResponse(_) => {
                let mut bodies = code.graph.bodies.iter();
                let nodes = bodies.find(|body| body.id == node.body).map(|it| &it.nodes);
                let origin = nodes.map(|nodes| nodes[node.index as usize].origin);
                let value = origin.and_then(|origin| value_around(&code.body, origin));
                value.map_or(Self::Markup, Self::Value)
            }
            place @ (BodyPlace::Function(_) | BodyPlace::Handed(_)) => match context {
                Context::Pure => {
                    let given = Given::of(code, place);
                    let who = given.map_or(NoteId::KeptFunction.into(), |given| given.question());
                    Self::Question(who)
                }
                Context::Task => {
                    let given = Given::of(code, place);
                    let is_form = given.is_some_and(|given| given.is_of_a_form());
                    Self::Code(if is_form {
                        NoteId::FunctionOfAForm
                    } else {
                        NoteId::FunctionOfAnAction
                    })
                }
                Context::Foreign => Self::Code(NoteId::FunctionForAPackage),
                Context::Initializer
                | Context::Handler
                | Context::Effect
                | Context::Server
                | Context::Test
                | Context::Worker => Self::Code(NoteId::Handler),
            },
            BodyPlace::Event(..) => Self::Code(NoteId::Handler),
            BodyPlace::Effect(_) => Self::Code(NoteId::AnEffect),
            BodyPlace::Mount(_) => Self::Code(NoteId::AMount),
            BodyPlace::Cleanup(_) => Self::Code(NoteId::ACleanup),
            BodyPlace::Timer(_) => Self::Code(NoteId::Timer),
        }
    }

    pub(super) fn said(self) -> Arg {
        match self {
            Self::Markup => NoteId::Markup.into(),
            Self::Question(name) | Self::Value(name) => name,
            Self::Code(name) => name.into(),
        }
    }
}

/// The argument that hands a function over, and the call that it's of.
struct Given<'a> {
    callee: &'a Callee,
    /// The name that's called: `filter` for `todos.filter(…)`.
    name: &'a Name,
    /// The parameter that it stands for, if the call names it.
    param: Option<&'a Name>,
}

impl<'a> Given<'a> {
    /// The one for the function whose body is at `place`. `None` where it's handed to no call.
    fn of(code: &'a CodeOf, place: BodyPlace) -> Option<Self> {
        let CodeOf { body, graph } = code;
        let mut bodies = graph.bodies.iter();
        let (around, call, value) = bodies.find_map(|around| {
            if let BodyPlace::Handed(value) = place {
                let mut nodes = 0..around.nodes.len() as u32;
                let call = nodes.find(|&node| {
                    let args = call_at(body, around, node).map(|(_, args)| args);
                    args.is_some_and(|args| args.iter().any(|arg| arg.value == value))
                });
                return Some((around, call?, value));
            }
            let BodyPlace::Function(function) = place else {
                return None;
            };
            let function = NodeKind::Value(ValueNode::Function(function));
            around.links.iter().find_map(|link| {
                let (LinkEnd::Node(to), Origin::Expr(value)) = (&link.to, link.cause) else {
                    return None;
                };
                let is_given = link.kind == LinkKind::Uses
                    && around.nodes[link.from as usize].kind == function
                    && call_at(body, around, *to).is_some();
                is_given.then_some((around, *to, value))
            })
        })?;
        let (called, args) = call_at(body, around, call)?;
        let NodeKind::Call(callee) = &around.nodes[call as usize].kind else {
            return None;
        };
        let name = if let Expr::Field { name, .. } = &body.exprs[called] {
            name
        } else if let Expr::Path(path) = &body.exprs[called] {
            path.segments.last()?
        } else {
            return None;
        };
        let mut args = args.iter();
        let arg =
            args.find(|arg| arg.value == value || body.values_of(arg.value).contains(&value))?;
        let param = arg.name.as_ref();
        Some(Self {
            callee,
            name,
            param,
        })
    }

    /// Whether `formFor(…)` takes it.
    fn is_of_a_form(&self) -> bool {
        matches!(self.callee, Callee::Api(key) if key.name.ident().map(Name::as_str) == Some(StdId::FORM_FOR.name()))
    }

    /// What it's called where it only answers a question.
    fn question(&self) -> Arg {
        let keeps = |param: &Name| matches!(self.callee, Callee::Api(key) if KeptAs::of(key, param) == Some(KeptAs::Question));
        if keeps(&Name::new("change")) {
            NoteId::OptimisticChange.into()
        } else if self.param.is_some_and(keeps) {
            NoteId::GroupOfAnAction.into()
        } else {
            Arg::Note(NoteId::FunctionFor, [self.name.clone().into()].into())
        }
    }
}

/// What the node `at` of `graph` calls, and with which arguments, if it's written as a call.
fn call_at<'a>(body: &'a Body, graph: &BodyGraph, at: u32) -> Option<(ExprId, &'a [CallArg])> {
    let node = &graph.nodes[at as usize];
    if let (NodeKind::Call(_), Origin::Expr(call)) = (&node.kind, node.origin)
        && let Expr::Call { callee, args, .. } = &body.exprs[call]
    {
        Some((*callee, args))
    } else {
        None
    }
}

/// What an error calls the value of the component that starts with the code `origin`. What's declared in a branch
/// belongs to the markup.
fn value_around(body: &Body, origin: Origin) -> Option<Arg> {
    let Origin::Expr(code) = origin else {
        return None;
    };
    body.blocks[body.root].stmts.iter().find_map(|&stmt| {
        let Stmt::Value {
            kind,
            local,
            init: Some(init),
            ..
        } = body.stmts[stmt]
        else {
            return None;
        };
        holds(body, init, code).then(|| match kind {
            ValueKind::Derived => NoteId::ADerived.into(),
            ValueKind::Source => NoteId::ASource.into(),
            ValueKind::Const | ValueKind::Mut | ValueKind::UrlMut | ValueKind::LocalMut => {
                let name = body.locals[local].name.clone();
                Arg::Note(NoteId::FirstValue, [name.into()].into())
            }
        })
    })
}

/// Whether `inner` stands somewhere in `outer`.
fn holds(body: &Body, outer: ExprId, inner: ExprId) -> bool {
    struct Search {
        wanted: ExprId,
        is_found: bool,
    }
    impl BodyVisitor for Search {
        fn visit_expr(&mut self, body: &Body, expr: ExprId) {
            self.is_found |= expr == self.wanted;
            if !self.is_found {
                walk_expr(self, body, expr);
            }
        }
    }
    let mut search = Search {
        wanted: inner,
        is_found: false,
    };
    search.visit_expr(body, outer);
    search.is_found
}
