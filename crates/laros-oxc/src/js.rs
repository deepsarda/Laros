//! JavaScript's types as plain data, as TypeScript wrote or resolved them. A package's saved file,
//! `.laros/npm/better-sqlite3.json`, has them as JSON (Compiler → 17. The command line and the driver → `laros add`),
//! and [`TsFile`](crate::TsFile) has those of a TypeScript file.
//!
//! What stands in a saved file and has no field here, like the version and where the package can run, is for others.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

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
    /// Whether it's declared with `let` or `var`, so that its own file can assign it at any time.
    #[serde(default, rename = "canChange")]
    pub can_change: bool,
}

/// A class, an interface or an object type.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct JsObject {
    pub type_params: Vec<JsTypeParam>,
    /// The types that it extends, whose fields and functions it has too.
    pub parents: Vec<JsType>,
    pub fields: Vec<JsField>,
    /// Its methods, one for each signature of one.
    pub functions: Vec<JsFunction>,
    /// How it's called itself.
    pub calls: Vec<JsSignature>,
    /// How it's called behind `new`.
    pub news: Vec<JsSignature>,
    /// What a `for` over it gives, and what's at a number in it.
    pub items: Option<JsType>,
    /// Whether it has names that aren't listed here: `[name: string]: number`.
    pub is_open: bool,
}

/// `Result = unknown`, or `T extends object`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct JsTypeParam {
    pub name: String,
    pub limit: Option<JsType>,
    pub default: Option<JsType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct JsField {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: JsType,
    #[serde(default)]
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct JsFunction {
    pub name: String,
    #[serde(flatten)]
    pub signature: JsSignature,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JsSignature {
    #[serde(default)]
    pub type_params: Vec<JsTypeParam>,
    #[serde(default)]
    pub params: Vec<JsParam>,
    pub returns: JsType,
    /// Whether its doc comment says `@nothrow`: a call gives its value, and a throw is a bug.
    #[serde(default)]
    pub nothrow: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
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
    /// The type of the value `name` that the module `path` exports, where a file exports it again:
    /// `export { name } from "path"`.
    ValueOf {
        path: String,
        name: String,
    },
    /// An object that only says what each name in it holds: `{ [name: string]: number }`.
    AnyNames(Box<JsType>),
    Union(Vec<JsType>),
    /// Only this text: `"open"`.
    Text(String),
    Function(Box<JsSignature>),
    /// One that isn't read yet, like an enum and `[string, ...number[]]`: nothing is known of it.
    Unread,
    /// One that only TypeScript can work out, as the file writes it: `Partial<Row>`. The text is empty where the file
    /// writes no type at all.
    WorkedOut(String),
}

impl JsType {
    /// The types that it's made of.
    #[must_use]
    pub fn parts(&self) -> Vec<&Self> {
        match self {
            Self::Named { args: parts, .. }
            | Self::Imported { args: parts, .. }
            | Self::Union(parts) => parts.iter().collect(),
            Self::AnyNames(value) => vec![value],
            Self::Function(it) => it.parts(),
            Self::String
            | Self::Number
            | Self::Boolean
            | Self::Null
            | Self::Undefined
            | Self::Void
            | Self::Unknown
            | Self::This
            | Self::Param(_)
            | Self::ValueOf { .. }
            | Self::Text(_)
            | Self::Unread
            | Self::WorkedOut(_) => Vec::new(),
        }
    }
}

impl JsObject {
    /// The types that it's made of.
    #[must_use]
    pub fn parts(&self) -> Vec<&JsType> {
        let mut parts: Vec<&JsType> = self.parents.iter().chain(&self.items).collect();
        parts.extend(self.fields.iter().map(|field| &field.ty));
        parts.extend(self.type_params.iter().flat_map(JsTypeParam::parts));
        let functions = self.functions.iter().map(|function| &function.signature);
        let signatures = functions.chain(&self.calls).chain(&self.news);
        parts.extend(signatures.flat_map(JsSignature::parts));
        parts
    }
}

impl JsSignature {
    fn parts(&self) -> Vec<&JsType> {
        let mut parts: Vec<&JsType> = self.params.iter().map(|param| &param.ty).collect();
        parts.push(&self.returns);
        parts.extend(self.type_params.iter().flat_map(JsTypeParam::parts));
        parts
    }
}

impl JsTypeParam {
    fn parts(&self) -> impl Iterator<Item = &JsType> {
        self.limit.iter().chain(&self.default)
    }
}
