//! Member signatures for `number` (API reference → 1. Values → `number`).

use crate::stdlib::dsl::{MemberSig, define_std_members};

pub(super) const NUMBER_MEMBERS: &[MemberSig] = define_std_members! {
    owner: "number",
    members: [
        { name: "parse", kind: StaticFn, params: [("text": string)], ret: (?number), replaces: ["parseInt", "parseFloat"], },
        { name: "compare", kind: Method, params: [("other": number)], ret: number, },
    ]
};
