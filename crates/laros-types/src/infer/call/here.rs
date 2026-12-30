//! `Link.here(page: 2)`: the address of this page with some of its `url` fields changed (API reference → 1.15 `Link`).
//! What it takes depends on the body it stands in, so no file of the library declares it.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_hir::{CallArg, ExprId, ItemKind, StdId, Stmt, ValueKind};

use crate::ty::Ty;

use super::super::InferCtx;

impl InferCtx<'_> {
    /// Types the call `call` of `Link.here`. `None` for any other function of the library.
    pub(in crate::infer::call) fn call_link_here(
        &mut self,
        call: ExprId,
        of: StdId,
        name: &Name,
        args: &[CallArg],
    ) -> Option<Ty> {
        if of != StdId::LINK || name.as_str() != "here" {
            return None;
        }
        let fields = self.url_fields();
        let is_field = |arg: &CallArg| {
            let name = arg.name.as_ref();
            name.is_none_or(|name| fields.iter().any(|(field, _, _)| field == name))
        };
        // A component names those of each page that renders it, too, and doesn't see them.
        let in_a_component = self.item.kind == ItemKind::Component;
        let (args, of_a_page): (Vec<CallArg>, Vec<CallArg>) = args
            .iter()
            .cloned()
            .partition(|arg| !in_a_component || is_field(arg));
        self.read_args(&of_a_page);
        self.check_args(call, "Link.here", &fields, &args, &BTreeMap::new());
        Some(Ty::std_adt(StdId::LINK, []))
    }

    /// The `url` fields of the body, with their types, as options: each may be left out.
    fn url_fields(&self) -> Vec<(Name, Ty, bool)> {
        let values = self.body.stmts.iter().filter_map(|(_, stmt)| {
            if let Stmt::Value {
                kind: ValueKind::UrlMut,
                local,
                ..
            } = stmt
            {
                Some(*local)
            } else {
                None
            }
        });
        let field = |local| {
            let name = self.body.locals[local].name.clone();
            (name, self.declared_ty(local), true)
        };
        values.map(field).collect()
    }
}
