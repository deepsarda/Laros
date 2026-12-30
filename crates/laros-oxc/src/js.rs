//! JavaScript's types as plain data, as TypeScript wrote or resolved them. A package's saved file,
//! `.laros/npm/better-sqlite3.json`, has them as JSON (Compiler → 17. The command line and the driver → `laros add`),
//! and [`TsFile`](crate::TsFile) has those of a TypeScript file.
//!
//! What stands in a saved file and has no field here, like the version and where the package can run, is for others.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SavedPackage {
    /// What each entry point of the package exports, by its name: `.` for `mysql2`, `./promise` for
    /// `mysql2/promise`. The default export is called `default`.
    pub exports: BTreeMap<String, BTreeMap<String, JsExport>>,
    /// Each class, interface and object type that the exports reach, by its full name: `Stripe.Checkout.Session`.
    pub types: BTreeMap<String, JsObject>,
}

/// What one exported name stands for: a type, a value, or both, as a class does.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct JsExport {
    #[serde(rename = "type")]
    pub ty: Option<JsType>,
    pub value: Option<JsType>,
}

/// A class, an interface or an object type.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct JsObject {
    pub type_params: Vec<JsTypeParam>,
    pub fields: Vec<JsField>,
    /// Its methods, one for each signature of one.
    pub functions: Vec<JsFunction>,
    /// How it's called itself.
    pub calls: Vec<JsSignature>,
    /// How it's called behind `new`.
    pub news: Vec<JsSignature>,
}

/// `Result = unknown`, or `T extends object`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct JsTypeParam {
    pub name: String,
    pub limit: Option<JsType>,
    pub default: Option<JsType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct JsField {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: JsType,
    #[serde(default)]
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct JsFunction {
    pub name: String,
    #[serde(flatten)]
    pub signature: JsSignature,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsSignature {
    #[serde(default)]
    pub type_params: Vec<JsTypeParam>,
    pub params: Vec<JsParam>,
    pub returns: JsType,
    /// Whether its doc comment says `@nothrow`: a call gives its value, and a throw is a bug.
    #[serde(default)]
    pub nothrow: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct JsParam {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: JsType,
    #[serde(default)]
    pub optional: bool,
    /// Whether it takes each further argument: `...params`.
    #[serde(default)]
    pub rest: bool,
}

/// `"string"`, `{ "param": "Result" }`, `{ "named": { "name": "Array", "args": ["string"] } }`,
/// `{ "union": ["string", "null"] }`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JsType {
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
    /// The type `name` that the module `path` exports, of another file or a package.
    Imported {
        path: String,
        /// `default` for the default export, and `default.Session` for what's in one.
        name: String,
        args: Vec<JsType>,
    },
    Union(Vec<JsType>),
    /// One that isn't read yet, like `"open" | "done"` and a function's: nothing is known of it.
    Unread,
    /// One that only TypeScript can work out, as the file writes it: `Partial<Row>`. The text is empty where the file
    /// writes no type at all.
    WorkedOut(String),
}
