//! Member signatures for `string` (API reference → 1. Values → `string`).

use crate::stdlib::dsl::{MemberSig, define_std_members};

pub(super) const STRING_MEMBERS: &[MemberSig] = define_std_members! {
    owner: "string",
    members: [
        { name: "length", kind: Property, params: [], ret: number, replaces: ["size", "len"], },
        { name: "isEmpty", kind: Property, params: [], ret: boolean, },
        { name: "characters", kind: Property, params: [], ret: (List<string>), replaces: ["charAt"], },
        { name: "lines", kind: Property, params: [], ret: (List<string>), },
        { name: "trim", kind: Method, params: [], ret: string, },
        { name: "trimStart", kind: Method, params: [], ret: string, },
        { name: "trimEnd", kind: Method, params: [], ret: string, },
        { name: "toLowerCase", kind: Method, params: [], ret: string, replaces: ["lower", "toLower"], },
        { name: "toUpperCase", kind: Method, params: [], ret: string, replaces: ["upper", "toUpper"], },
        { name: "startsWith", kind: Method, params: [("prefix": string)], ret: boolean, },
        { name: "endsWith", kind: Method, params: [("suffix": string)], ret: boolean, },
        { name: "includes", kind: Method, params: [("part": string | Regex)], ret: boolean, replaces: ["contains"], },
        { name: "indexOf", kind: Method, params: [("part": string), ("from": number = default)], ret: (?number), },
        { name: "lastIndexOf", kind: Method, params: [("part": string), ("from": number = default)], ret: (?number), },
        { name: "take", kind: Method, params: [("n": number)], ret: string, replaces: ["slice", "substring", "substr"], },
        { name: "takeLast", kind: Method, params: [("n": number)], ret: string, },
        { name: "skip", kind: Method, params: [("n": number)], ret: string, },
        { name: "skipLast", kind: Method, params: [("n": number)], ret: string, },
        { name: "split", kind: Method, params: [("separator": string | Regex)], ret: (List<string>), },
        {
            name: "replaceAll", kind: Method,
            params: [("find": string | Regex), ("with": string | (fn(RegexMatch) -> string))],
            ret: string,
        },
        {
            name: "replaceFirst", kind: Method,
            params: [("find": string | Regex), ("with": string | (fn(RegexMatch) -> string))],
            ret: string,
            replaces: ["replace"],
        },
        { name: "find", kind: Method, params: [("pattern": Regex)], ret: (?RegexMatch), replaces: ["match", "exec"], },
        { name: "findAll", kind: Method, params: [("pattern": Regex)], ret: (List<RegexMatch>), replaces: ["matchAll"], },
        { name: "padStart", kind: Method, params: [("length": number), ("with": string = default)], ret: string, },
        { name: "padEnd", kind: Method, params: [("length": number), ("with": string = default)], ret: string, },
        { name: "repeat", kind: Method, params: [("times": number)], ret: string, },
        { name: "normalize", kind: Method, params: [("form": NormalForm = default)], ret: string, },
        { name: "compare", kind: Method, params: [("other": string)], ret: number, },
        { name: "from", kind: StaticFn, params: [("b": Bytes)], ret: string, },
    ]
};
