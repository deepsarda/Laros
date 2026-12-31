//! The cases of a union, as a pattern names them (Language specification → Patterns → Pattern
//! forms). A type case, like `type Admin`, is a case with one field: its value.

use std::sync::Arc;

use laros_base::{ItemKind, Name};
use laros_hir::CurrencyId;

use crate::decl::{DeclDb, TypeDecl, TypeDeclKind, UnionMemberDecl, UnionMemberKind};
use crate::fits::{FitResult, FitSite, apply_pii, fits, peel_pii};
use crate::library::{is_caught, is_written_with_braces};
use crate::packages::{is_of_a_package, is_unlisted};
use crate::ty::{AdtTy, Ty, TypeDefId, print_ty};

/// The way from a value to one of its cases, outermost first: the union, and which of its
/// members. `User` in an `Actor` takes two steps, `Account` and then `User`.
pub type CasePath = Vec<(TypeDefId, usize)>;

/// One case of a union.
#[derive(Debug, Clone)]
pub(crate) struct Case {
    /// The name that a pattern gives it: `Circle`, or `Admin` for `type Admin`.
    pub(crate) name: Name,
    /// The type, when it's a type case.
    pub(crate) member: Option<Ty>,
    /// Whether the pattern that a message shows for it starts with its name: `Admin(value)`. The name doesn't say which
    /// one of two `List`s is meant, and a type that a type parameter stands for and `Chart.Bar` have none that a pattern
    /// can start with. A `string` is shown as `string value`.
    has_own_name: bool,
    /// The field whose text says that an object of a package's union is this one. The case is named from that text, and
    /// not from its type.
    pub(crate) told_by: Option<Name>,
    pub(crate) fields: Vec<(Name, Ty)>,
    /// Whether it's a state of a live value. A pattern of one may leave off its last fields, and the last of
    /// all is what the platform tells about the state (The states of live values).
    pub(crate) is_state: bool,
}

impl Case {
    /// The case that is the type `member`.
    pub(crate) fn of_type(member: Ty) -> Self {
        Self {
            name: type_case_name(&member),
            has_own_name: matches!(member, Ty::Adt(_)),
            fields: vec![(Name::new("value"), member.clone())],
            member: Some(member),
            told_by: None,
            is_state: false,
        }
    }

    /// Whether its name is that of a type, which can be written where a type goes.
    pub(crate) const fn is_a_type(&self) -> bool {
        self.member.is_some() && self.told_by.is_none()
    }

    /// Whether it says all by its name, so that a pattern has nothing to bind: `Free`, or `type Guest`
    /// where `Guest` is a record without fields.
    pub(crate) fn holds_nothing(&self, db: &dyn DeclDb) -> bool {
        self.member
            .as_ref()
            .map_or(self.fields.is_empty(), |ty| is_empty_record(db, ty))
    }

    /// The pattern that takes the whole case and names what it holds: `Rect(width, height)`,
    /// `Admin(value)` or `Free`. `Admin value` would only work in a file that imports `Admin`, but one without a name of
    /// its own is shown that way: `string value`. `print` writes a type.
    pub(crate) fn as_pattern(
        &self,
        db: &dyn DeclDb,
        print: impl FnOnce(&Ty) -> Box<str>,
    ) -> String {
        if let (Some(ty), false, [(field, _)]) = (&self.member, self.has_own_name, &self.fields[..])
        {
            return format!("{} {field}", print(ty));
        }
        if self.holds_nothing(db) {
            return self.name.to_string();
        }
        let mut names: Vec<&str> = self.fields.iter().map(|(name, _)| name.as_str()).collect();
        if self.is_state {
            names.pop();
        }
        if names.is_empty() {
            return self.name.to_string();
        }
        format!("{}({})", self.name, names.join(", "))
    }
}

/// Whether `ty` is a record without fields, whose name alone is its value: `NotFound`.
pub(crate) fn is_empty_record(db: &dyn DeclDb, ty: &Ty) -> bool {
    let Ty::Adt(adt) = ty else {
        return false;
    };
    if matches!(adt.def, TypeDefId::Currency(_)) {
        return true;
    }
    let key = adt.def.key().filter(|_| is_written_with_braces(&adt.def));
    let declared = key.and_then(|key| db.type_decl(key));
    declared.is_some_and(|decl| {
        matches!(&decl.kind, TypeDeclKind::Record { fields, .. } if fields.is_empty())
            && !decl.has_lost_part
    })
}

/// A union and what its type parameters stand for.
#[derive(Debug, Clone)]
pub(crate) struct Union {
    adt: Arc<AdtTy>,
    members: Members,
}

#[derive(Debug, Clone)]
enum Members {
    Declared(Arc<TypeDecl>),
    /// `Currency`: a type case for each currency.
    Currencies,
}

impl Union {
    /// The union that `ty` is. `None` for any other type.
    pub(crate) fn of(db: &dyn DeclDb, ty: &Ty) -> Option<Self> {
        let Ty::Adt(adt) = ty else {
            return None;
        };
        let members = if adt.def.is_std_named("Currency") {
            Members::Currencies
        } else {
            // The key says what's no union, so a record's fields aren't read for it.
            let key = adt.def.key().filter(|key| key.kind == ItemKind::Union)?;
            Members::Declared(db.type_decl(key)?)
        };
        let adt = adt.clone();
        Some(Self { adt, members })
    }

    pub(crate) fn def(&self) -> &TypeDefId {
        &self.adt.def
    }

    /// Whether its cases are the states of a live value.
    fn is_live(&self) -> bool {
        matches!(self.adt.def, TypeDefId::Std(id) if id.is_live())
    }

    /// Whether nobody knows all of its cases: an error took one out of the declaration, or one is a type that nobody
    /// knows, like one that isn't imported.
    pub(crate) fn has_lost_case(&self) -> bool {
        let is_unknown = |member: &UnionMemberDecl| {
            let UnionMemberKind::TypeCase { ty } = &member.kind else {
                return false;
            };
            ty.contains_unknown()
        };
        match &self.members {
            Members::Declared(decl) => decl.has_lost_part || self.declared().iter().any(is_unknown),
            Members::Currencies => false,
        }
    }

    /// Whether an arm that names one of its cases asks for the others too (Patterns → Name every case).
    pub(crate) fn has_to_be_named_whole(&self) -> bool {
        let is_the_platforms = match &self.adt.def {
            TypeDefId::Std(id) => id.may_end_with_a_catch_all(),
            def @ TypeDefId::Item(_) => is_caught(def),
            TypeDefId::Currency(_) => false,
        };
        !is_the_platforms
    }

    pub(crate) fn len(&self) -> usize {
        match &self.members {
            Members::Declared(_) => self.declared().len(),
            Members::Currencies => CurrencyId::all().len(),
        }
    }

    /// What its type parameters stand for.
    pub(crate) fn args(&self) -> &[Ty] {
        &self.adt.args
    }

    /// Whether the case `member` of it is the one of a package's union for a value that isn't listed.
    pub(crate) fn is_for_the_rest(&self, member: &UnionMemberDecl) -> bool {
        is_unlisted(member) && is_of_a_package(self.def())
    }

    /// Its cases as they're declared.
    pub(crate) fn declared(&self) -> &[UnionMemberDecl] {
        if let Members::Declared(decl) = &self.members
            && let TypeDeclKind::Union { members, .. } = &decl.kind
        {
            members
        } else {
            &[]
        }
    }

    /// The case at `index`, in the union's order.
    pub(crate) fn case(&self, index: usize) -> Option<Case> {
        let member = match &self.members {
            Members::Declared(_) => match &self.declared().get(index)?.kind {
                UnionMemberKind::NewCase { name, fields } => {
                    let fields = fields
                        .iter()
                        .map(|field| (field.name.clone(), field.ty.subst_params(&self.adt.args)))
                        .collect();
                    return Some(Case {
                        name: name.clone(),
                        member: None,
                        has_own_name: true,
                        told_by: None,
                        fields,
                        is_state: self.is_live(),
                    });
                }
                UnionMemberKind::TaggedObject { name, field, ty } => {
                    return Some(Case {
                        name: name.clone(),
                        told_by: Some(field.clone()),
                        ..Case::of_type(ty.clone())
                    });
                }
                UnionMemberKind::TypeCase { ty } => {
                    let mut case = Case::of_type(ty.subst_params(&self.adt.args));
                    case.has_own_name = self.finds_by_name(ty);
                    return Some(case);
                }
            },
            Members::Currencies => Ty::adt(TypeDefId::Currency(CurrencyId::all().nth(index)?), []),
        };
        Some(Case::of_type(member))
    }

    /// Whether the name of the member `ty`, as it's declared, says that it's the one.
    fn finds_by_name(&self, ty: &Ty) -> bool {
        let Ty::Adt(adt) = ty else {
            return false;
        };
        let name = adt.def.name();
        let members = self.declared().iter();
        let of_that_name = members.filter(|member| match &member.kind {
            UnionMemberKind::TypeCase { ty: Ty::Adt(adt) } => adt.def.name() == name,
            UnionMemberKind::TypeCase { .. }
            | UnionMemberKind::NewCase { .. }
            | UnionMemberKind::TaggedObject { .. } => false,
        });
        !name.contains('.') && of_that_name.count() == 1
    }

    /// The case that a pattern names `name`, and where it stands in the union.
    pub(crate) fn case_named(&self, name: &str) -> Option<(usize, Case)> {
        let index = match &self.members {
            Members::Declared(_) => {
                self.declared()
                    .iter()
                    .position(|member| match &member.kind {
                        UnionMemberKind::NewCase { name: case, .. }
                        | UnionMemberKind::TaggedObject { name: case, .. } => case.as_str() == name,
                        UnionMemberKind::TypeCase { ty } => type_case_name(ty).as_str() == name,
                    })?
            }
            Members::Currencies => {
                CurrencyId::all().position(|currency| currency.name() == name)?
            }
        };
        Some((index, self.case(index)?))
    }

    /// The texts that are cases of a package's union, or the names of the cases that hold nothing.
    pub(crate) fn texts(&self) -> impl Iterator<Item = &str> {
        self.declared().iter().filter_map(text_that_is)
    }

    /// The only text that a value of it can be, like the `"order.created"` that tells an event from others.
    pub(crate) fn only_text(&self) -> Option<&str> {
        self.texts().next().filter(|_| self.len() == 2)
    }

    /// The case of a package's union that the `text` is (API reference → 7.3 → Naming a package's union members).
    pub(crate) fn case_of_text(&self, text: &str) -> Option<usize> {
        let mut members = self.declared().iter();
        let at = members.position(|member| text_that_is(member) == Some(text));
        at.filter(|_| is_of_a_package(self.def()))
    }

    /// Whether it's a union of a project whose cases are only names, as in `Free | Paid`. Its JSON form is a text.
    pub(crate) fn is_of_names(&self) -> bool {
        let is_yours = self.def().as_item().is_some() && !is_of_a_package(self.def());
        let mut members = self.declared().iter();
        is_yours && members.all(|member| text_that_is(member).is_some())
    }

    /// Whether each text of this union is one of the `other`'s, where both are a package's texts or a project's names. One
    /// with a `@named` or an error in it may have any.
    pub(crate) fn texts_are_in(&self, other: &Self) -> bool {
        let is_named = |attr: &Name| attr.as_str() == "named";
        let may_have_any = |union: &Self| {
            let mut members = union.declared().iter();
            union.has_lost_case() || members.any(|member| member.attrs.iter().any(is_named))
        };
        may_have_any(self)
            || may_have_any(other)
            || self.texts().all(|text| other.texts().any(|it| it == text))
    }

    /// The text that the case at `index` is.
    pub(crate) fn text_at(&self, index: usize) -> Option<&str> {
        self.declared().get(index).and_then(text_that_is)
    }

    pub(crate) fn cases(&self) -> impl Iterator<Item = Case> {
        (0..self.len()).filter_map(|index| self.case(index))
    }

    /// The names of the cases that code can make. The one for a value that isn't listed only comes out of a package.
    pub(crate) fn names_to_write(&self) -> Vec<Name> {
        let rest = self
            .declared()
            .iter()
            .position(|it| self.is_for_the_rest(it));
        let cases = self.cases().enumerate();
        let cases = cases.filter(|(at, _)| Some(*at) != rest);
        cases.map(|(_, case)| case.name).collect()
    }
}

/// The text that `member` of a package's union is. Its case for a value that isn't listed holds that value.
pub(crate) fn text_that_is(member: &UnionMemberDecl) -> Option<&str> {
    let kind = &member.kind;
    let is_one = matches!(kind, UnionMemberKind::NewCase { fields, .. } if fields.is_empty());
    is_one.then_some(&*member.tag)
}

/// What the case of the member `ty` is called. A label changes nothing about it: `User` for a `type Pii<User>`.
fn type_case_name(ty: &Ty) -> Name {
    let (ty, _) = peel_pii(ty);
    if let Ty::Adt(adt) = ty {
        Name::new(adt.def.name())
    } else {
        Name::new(&print_ty(ty))
    }
}

/// `from`, and what's a member of it as far down as a fit reaches. The members of a union with a label have it too.
fn all_in(db: &dyn DeclDb, from: &Ty) -> Vec<Ty> {
    let mut all = vec![from.clone()];
    let mut seen = Vec::new();
    let mut next = 0;
    while let Some(ty) = all.get(next).cloned() {
        next += 1;
        let (ty, is_labeled) = peel_pii(&ty);
        if let Some(union) = Union::of(db, ty).filter(|it| !seen.contains(it.def())) {
            let members = union.cases().filter_map(|case| case.member);
            all.extend(members.map(|ty| apply_pii(ty, is_labeled)));
            seen.push(union.def().clone());
        }
    }
    all
}

/// The member of `from` that's declared as `def`, with its type arguments, as far down as a fit reaches: `Page<Todo>` for
/// `Page`. It may be `from` itself.
pub(crate) fn member_declared_as(db: &dyn DeclDb, from: &Ty, def: &TypeDefId) -> Option<Ty> {
    let is_it = |ty: &Ty| matches!(peel_pii(ty).0, Ty::Adt(adt) if adt.def == *def);
    all_in(db, from).into_iter().find(is_it)
}

/// `ty` as a test or a pattern finds it in a `whole`. It has the label where it's a value of a labeled member: a
/// `Pii<User>` for the `User` of a `type Pii<User>` (Types → Labels, rule 6).
pub(crate) fn as_held_in(db: &dyn DeclDb, whole: &Ty, ty: Ty) -> Ty {
    let is_labeled = all_in(db, whole).iter().any(|member| {
        let (member, is_labeled) = peel_pii(member);
        let fit = is_labeled.then(|| fits(db, &ty, member, FitSite::Normal));
        fit.is_some_and(|fit| fit.is_ok() && fit != FitResult::Unknown)
    });
    apply_pii(ty, is_labeled)
}

/// Whether a type is a member of another one, as far down as a fit reaches (rule 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Way {
    /// It's the type itself when the path is empty.
    Of(CasePath),
    NoMember,
    /// An error somewhere in a declaration leaves it open.
    Unknown,
}

/// Whether one of the types that fit the union `ty` is one that nobody knows, as far down as a fit reaches. No
/// member is a `void`, so only an error leaves it open whether one fits.
pub(crate) fn has_unknown_member(db: &dyn DeclDb, ty: &Ty) -> bool {
    way_to(db, ty, &Ty::Void) == Way::Unknown
}

/// The way from a value of the type `from` to its member `to`, whose label may be left off.
pub(crate) fn way_to(db: &dyn DeclDb, from: &Ty, to: &Ty) -> Way {
    if from == to {
        return Way::Of(CasePath::new());
    }
    let path = match fits(db, to, from, FitSite::Normal) {
        FitResult::IntoUnion(path) => path,
        FitResult::Unknown => return Way::Unknown,
        FitResult::Exact | FitResult::Narrowed | FitResult::Mismatch => return Way::NoMember,
    };
    // A type may also fit a member that it isn't, like a `Money<Usd>` and `Money<Currency>`.
    let last = path.iter().try_fold(from.clone(), |ty, (_, index)| {
        Union::of(db, peel_pii(&ty).0)?.case(*index)?.member
    });
    if last.is_some_and(|last| last.without_labels() == to.without_labels()) {
        Way::Of(path)
    } else {
        Way::NoMember
    }
}
