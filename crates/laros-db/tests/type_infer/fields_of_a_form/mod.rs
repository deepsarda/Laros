//! `form.title`, one field of a form or a draft: what reading it gives, where it's passed on, who sets it, which name
//! it can't have, and the case of an error that names it (API reference → 11.1 Forms → A form's members and Field checks,
//! and 11.3 Drafts).

mod kept;
mod named_by_a_case;
mod named_like_a_member;
mod passed_on;
mod read;
mod read_in_a_handler;
mod recorded;
mod set;

use laros_diagnostics::messages::{T014, T016};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

/// A record with a field of each kind that a form can have, and a function that a form runs.
const PROFILE: &str = "\
union Plan = Free | Pro
newtype Slug(string)
impl Slug { function boolean check() { return self.value.isEmpty } }
record Profile {
  string title
  Pii<string> email
  Password password
  boolean news
  Set<string> tags
  List<Upload> photos
  number age
  PlainDate day
  PlainDate until
  Duration pause
  Plan plan
  Slug slug
  Upload photo
  Pii<PlainDate> born
  string? nick
}
record Saved { string title }
record Note { string title; PlainDate day }
function T same<T>(T value) { return value }
function Saved save(Profile profile) { return Saved { title: profile.title } }
";

/// Components that take a field, and some that take a value.
const FIELDS: &str = "\
component TextField(Field<string> field) { <input field=@{field} /> }
component DayField(Field<PlainDate> field) { <input type=\"date\" field=@{field} /> }
component PasswordField(Field<Password> field) { <input type=\"password\" field=@{field} /> }
component MaybeField(Field<string>? field) { <p>@{field ?? nothing}</p> }
component Checked<T>(Field<T> field, FieldCheck? check) { <p>@{if (check != null) \"Look again\" else \"\"}</p> }
component Words(string text) { <p>@{text}</p> }
component Day(PlainDate day) { <p>@{day.year}</p> }
component MaybeDay(PlainDate? day) { <p>@{day?.year ?? nothing}</p> }
";

const BESIDE: &[(&str, &str)] = &[
    ("lib/profile.lr", PROFILE),
    ("ui/fields.component.lr", FIELDS),
];

const FORM: &str = "form: Form<Profile, Saved>";
const DRAFT: &str = "draft: Draft<Note>";

/// A component that got a form and a draft from the one that made them.
const SHOWN: InProject<'static> = InProject {
    path: "ui/shown.component.lr",
    item: "Shown",
    before: "\
import { Note, Plan, Profile, Saved, Slug, same } from \"~/lib/profile\"
import { Checked, Day, DayField, MaybeDay, MaybeField, PasswordField, TextField, Words } from \"./fields.component\"

component Shown(Form<Profile, Saved> form, Draft<Note> draft) {",
    after: "}\n",
    beside: BESIDE,
    without_a_type: &[],
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn may_be_null(inner: &'static str, name: &'static str) -> Says {
    T014::NullableReceiver { inner, name }.into()
}

/// A member whose name is a slip of another one.
fn near_member(ty: &'static str, name: &'static str, near: &'static str) -> Says {
    T014::Near { ty, name, near }.into()
}

fn no_member(ty: &'static str, name: &'static str) -> Says {
    T014::NoSuchMember { ty, name }.into()
}

fn not_a_field(name: &'static str) -> Says {
    T016::NotAField { name }.into()
}
