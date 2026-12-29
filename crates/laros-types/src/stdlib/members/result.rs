//! Member signatures for `Result<T, E>` (API reference → 2. Failures → `Members of Result`).

use crate::stdlib::dsl::{MemberSig, define_std_members};

pub(super) const RESULT_MEMBERS: &[MemberSig] = define_std_members! {
    owner: "Result",
    members: [
        { name: "orBug", kind: Method, params: [("reason": string)], ret: (@owner 0), replaces: ["unwrap", "expect"], },
        { name: "orUnavailable", kind: Method, params: [("reason": string)], ret: (Result<(@owner 0), never>), },
        { name: "map", kind: Method, tparams: ["U"], params: [("f": (fn((@owner 0)) -> (@meth 0)))], ret: (Result<(@meth 0), (@owner 1)>), },
        { name: "mapError", kind: Method, tparams: ["F"], params: [("f": (fn((@owner 1)) -> (@meth 0)))], ret: (Result<(@owner 0), (@meth 0)>), },
    ]
};
