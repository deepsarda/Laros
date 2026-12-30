//! Values that arms leave out or catch, as a message writes them: a case by its name, `Rect`, one
//! inside another as a pattern, `Failed(App(Gone))`, and the arm to add, `Rect(width, height)`.

use laros_base::Name;
use laros_diagnostics::{Arg, NoteId};

use crate::cases::Case;
use crate::infer::{NULL, VALUE};
use crate::ty::{Ty, print_known};

use super::lower::{Kind, Lowering};
use super::values::{Caught, Value, Values};

/// How much of a case is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
    /// Its name, for a list: `Rect`.
    Name,
    /// The pattern of an arm that takes it, with a name for each thing it holds:
    /// `Rect(width, height)`.
    Pattern,
}

impl Lowering<'_> {
    /// The holes `cases` and `example` for the values `left_out` of the type `matched`.
    pub(super) fn left_out(&mut self, left_out: Vec<Value>, matched: usize) -> (Arg, String) {
        let mut values = Vec::new();
        for value in left_out {
            self.list(value, matched, &mut values);
        }
        if let [value] = values.as_slice()
            && let Some(ty) = self.any_other_of(value, matched)
        {
            let ty = Arg::Ty(self.print_ty(self.ty(ty)));
            return (NoteId::AnyOther.with([ty]), String::from("_"));
        }
        self.cases_and_example(&values, matched)
    }

    /// The holes `cases` and `example` for the cases `caught` by one arm.
    pub(super) fn caught(&self, caught: &[Caught], matched: usize) -> (Arg, String) {
        let values = caught
            .iter()
            .map(|caught| self.value_of(&caught.way, caught.case, matched));
        self.cases_and_example(&values.collect::<Vec<_>>(), matched)
    }

    fn cases_and_example(&self, values: &[Value], matched: usize) -> (Arg, String) {
        let names = values
            .iter()
            .map(|value| Name::new(&self.write(value, matched, Style::Name)));
        let cases = Arg::names(NoteId::Names, names);
        let example = values.first();
        let example = example.map(|value| self.write(value, matched, Style::Pattern));
        (cases, example.unwrap_or_default())
    }

    /// Adds `value` to `all`. One that no arm looks at becomes each of its cases.
    fn list(&mut self, value: Value, ty: usize, all: &mut Vec<Value>) {
        // A type that isn't known is listed as it is.
        let _ = self.read(ty);
        match (self.kind(ty).clone(), value) {
            (Kind::Nullable(inner), Value::Any) => {
                all.push(whole(NULL, 0));
                self.list_value(Value::Any, inner, all);
            }
            (Kind::Nullable(inner), Value::Case { case, mut fields }) if case == VALUE => {
                self.list_value(fields.pop().unwrap_or(Value::Any), inner, all);
            }
            (Kind::Boolean | Kind::Union(_), Value::Any) => {
                if let Values::Cases { cases, .. } = &self.values[ty] {
                    let cases = cases.iter().enumerate().filter(|(_, case)| case.exists);
                    all.extend(cases.map(|(index, case)| whole(index, case.fields.len())));
                }
            }
            (_, value) => all.push(value),
        }
    }

    /// Lists what's in a nullable.
    fn list_value(&mut self, value: Value, ty: usize, all: &mut Vec<Value>) {
        let mut values = Vec::new();
        self.list(value, ty, &mut values);
        all.extend(values.into_iter().map(|value| Value::Case {
            case: VALUE,
            fields: vec![value],
        }));
    }

    /// The type of `value` when it's what single numbers or texts leave over.
    fn any_other_of(&self, value: &Value, ty: usize) -> Option<usize> {
        match (self.kind(ty), value) {
            (_, Value::AllBut(_)) => Some(ty),
            (Kind::Nullable(inner), Value::Case { fields, .. }) => {
                self.any_other_of(fields.first()?, *inner)
            }
            _ => None,
        }
    }

    fn field(&self, ty: usize, (case, field): (usize, usize)) -> usize {
        match &self.values[ty] {
            Values::Cases { cases, .. } => cases[case].fields[field],
            Values::Endless => ty,
        }
    }

    /// The value with the case `case` at the end of `way`, whatever is beside it.
    fn value_of(&self, way: &[(usize, usize)], case: usize, ty: usize) -> Value {
        let Some((&(outer, field), way)) = way.split_first() else {
            return whole(case, self.count(ty, case));
        };
        let mut fields = vec![Value::Any; self.count(ty, outer)];
        fields[field] = self.value_of(way, case, self.field(ty, (outer, field)));
        Value::Case {
            case: outer,
            fields,
        }
    }

    fn count(&self, ty: usize, case: usize) -> usize {
        match &self.values[ty] {
            Values::Cases { cases, .. } => cases[case].fields.len(),
            Values::Endless => 0,
        }
    }

    fn write(&self, value: &Value, ty: usize, style: Style) -> String {
        let Value::Case { case, fields } = value else {
            let name = self.print_ty(self.ty(ty));
            return match style {
                Style::Name => name.into(),
                Style::Pattern => format!("{name} value"),
            };
        };
        match self.kind(ty) {
            Kind::Unread | Kind::Endless => String::from("_"),
            Kind::Boolean => (*case == 0).to_string(),
            Kind::Nullable(_) if *case == NULL => String::from("null"),
            Kind::Nullable(inner) => fields.first().map_or_else(
                || String::from("_"),
                |value| self.write(value, *inner, style),
            ),
            Kind::Union(union) => union.case(*case).map_or_else(
                || String::from("_"),
                |of_union| {
                    let types: Vec<usize> = (0..fields.len())
                        .map(|field| self.field(ty, (*case, field)))
                        .collect();
                    self.write_case(&of_union, fields, &types, style)
                },
            ),
        }
    }

    fn write_case(&self, case: &Case, fields: &[Value], types: &[usize], style: Style) -> String {
        let is_whole = match style {
            Style::Name => fields.iter().all(|field| *field == Value::Any),
            Style::Pattern => fields.iter().all(is_no_case),
        };
        if is_whole && style == Style::Pattern {
            return case.as_pattern(self.db, |ty| self.print_ty(ty));
        }
        if is_whole {
            let ty = case.member.as_ref().filter(|_| case.is_a_type());
            return ty.map_or_else(|| case.name.to_string(), |ty| self.print_ty(ty).into());
        }
        if case.member.is_some()
            && let ([value], [ty]) = (fields, types)
            && !self.stands_in_its_union(value, *ty, style)
        {
            return self.write(value, *ty, style);
        }
        let written = fields.iter().zip(types).zip(&case.fields);
        let mut written: Vec<String> = written
            .map(|((value, &ty), (name, _))| match style {
                _ if !is_no_case(value) => self.write(value, ty, style),
                Style::Name => String::from("_"),
                Style::Pattern => name.to_string(),
            })
            .collect();
        // What the platform tells about a state may be left off.
        if case.is_state && fields.last().is_some_and(is_no_case) {
            written.pop();
        }
        format!("{}({})", case.name, written.join(", "))
    }

    /// Whether `value` is written inside its union, where something around it is matched: `TitleError(Empty)`. In a
    /// list a type stands alone, like `Admin`.
    fn stands_in_its_union(&self, value: &Value, ty: usize, style: Style) -> bool {
        match (self.kind(ty), value) {
            (Kind::Union(union), Value::Case { case, .. }) => {
                let of_union = union.case(*case);
                style == Style::Pattern || of_union.is_some_and(|case| case.member.is_none())
            }
            _ => false,
        }
    }

    fn print_ty(&self, ty: &Ty) -> Box<str> {
        let params = &self.body.type_params;
        print_known(ty, |id| {
            let name = params.get(id.0 as usize);
            name.map_or_else(|| "_".into(), |name| name.as_str().into())
        })
    }
}

fn whole(case: usize, fields: usize) -> Value {
    Value::Case {
        case,
        fields: vec![Value::Any; fields],
    }
}

fn is_no_case(value: &Value) -> bool {
    !matches!(value, Value::Case { .. })
}
