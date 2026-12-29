//! A package's saved file, `.laros/npm/better-sqlite3.json`: JavaScript's types, as TypeScript wrote or resolved
//! them (Compiler → 17. The command line and the driver → `laros add`). Nothing else reads its text.
//!
//! What stands in it and has no field here, like the version and where the package can run, is for others.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct SavedPackage {
    /// What each entry point of the package exports, by its name: `.` for `mysql2`, `./promise` for
    /// `mysql2/promise`. The default export is called `default`.
    pub(super) exports: BTreeMap<String, BTreeMap<String, JsExport>>,
    /// Each class, interface and object type that the exports reach, by its full name: `Stripe.Checkout.Session`.
    pub(super) types: BTreeMap<String, JsObject>,
}

/// What one exported name stands for: a type, a value, or both, as a class does.
#[derive(Debug, Deserialize)]
pub(super) struct JsExport {
    #[serde(rename = "type")]
    pub(super) ty: Option<JsType>,
    pub(super) value: Option<JsType>,
}

/// A class, an interface or an object type.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct JsObject {
    pub(super) type_params: Vec<JsTypeParam>,
    pub(super) fields: Vec<JsField>,
    /// Its methods, one for each signature of one.
    pub(super) functions: Vec<JsFunction>,
    /// How it's called itself.
    pub(super) calls: Vec<JsSignature>,
    /// How it's called behind `new`.
    pub(super) news: Vec<JsSignature>,
}

/// `Result = unknown`, or `T extends object`.
#[derive(Debug, Deserialize)]
pub(super) struct JsTypeParam {
    pub(super) name: String,
    pub(super) limit: Option<JsType>,
    pub(super) default: Option<JsType>,
}

#[derive(Debug, Deserialize)]
pub(super) struct JsField {
    pub(super) name: String,
    #[serde(rename = "type")]
    pub(super) ty: JsType,
    #[serde(default)]
    pub(super) optional: bool,
}

#[derive(Debug, Deserialize)]
pub(super) struct JsFunction {
    pub(super) name: String,
    #[serde(flatten)]
    pub(super) signature: JsSignature,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct JsSignature {
    #[serde(default)]
    pub(super) type_params: Vec<JsTypeParam>,
    pub(super) params: Vec<JsParam>,
    pub(super) returns: JsType,
}

#[derive(Debug, Deserialize)]
pub(super) struct JsParam {
    pub(super) name: String,
    #[serde(rename = "type")]
    pub(super) ty: JsType,
    #[serde(default)]
    pub(super) optional: bool,
    /// Whether it takes each further argument: `...params`.
    #[serde(default)]
    pub(super) rest: bool,
}

/// `"string"`, `{ "param": "Result" }`, `{ "named": { "name": "Array", "args": ["string"] } }`,
/// `{ "union": ["string", "null"] }`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum JsType {
    String,
    Number,
    Boolean,
    Null,
    Undefined,
    Void,
    /// `any`, `unknown`, `{}` and `object`, and what only TypeScript can work out from a call's arguments.
    Unknown,
    /// The type of the object that a method is called on.
    This,
    Param(String),
    /// One of [`SavedPackage::types`], or a type of JavaScript's own, like `Array` and `Date`. Each type argument is
    /// written out, also one that TypeScript lets code leave off.
    Named {
        name: String,
        #[serde(default)]
        args: Vec<JsType>,
    },
    Union(Vec<JsType>),
}
