//! Member signatures for `Map<K, V>` (API reference → 1. Values → `Map<K, V>`).

use crate::stdlib::dsl::{MemberSig, define_std_members};

pub(super) const MAP_MEMBERS: &[MemberSig] = define_std_members! {
    owner: "Map",
    members: [
        { name: "length", kind: Property, params: [], ret: number, replaces: ["size", "len"], },
        { name: "isEmpty", kind: Property, params: [], ret: boolean, },
        { name: "keys", kind: Property, params: [], ret: (List<(@owner 0)>), },
        { name: "values", kind: Property, params: [], ret: (List<(@owner 1)>), },
        { name: "entries", kind: Property, params: [], ret: (List<(MapEntry<(@owner 0), (@owner 1)>)>), },
        { name: "with", kind: Method, params: [("key": (@owner 0)), ("value": (@owner 1))], ret: (Map<(@owner 0), (@owner 1)>), },
        { name: "set", kind: MutatingMethod, params: [("key": (@owner 0)), ("value": (@owner 1))], ret: void, flags: { copy_twin: Some("with") }, },
        { name: "removed", kind: Method, params: [("key": (@owner 0))], ret: (Map<(@owner 0), (@owner 1)>), },
        { name: "remove", kind: MutatingMethod, params: [("key": (@owner 0))], ret: void, replaces: ["delete"], flags: { copy_twin: Some("removed") }, },
        { name: "updated", kind: Method, params: [("key": (@owner 0)), ("f": (fn((?(@owner 1))) -> (@owner 1)))], ret: (Map<(@owner 0), (@owner 1)>), },
        { name: "update", kind: MutatingMethod, params: [("key": (@owner 0)), ("f": (fn((?(@owner 1))) -> (@owner 1)))], ret: void, flags: { copy_twin: Some("updated") }, },
        { name: "get", kind: Method, params: [("key": (@owner 0))], ret: (?(@owner 1)), },
        { name: "has", kind: Method, params: [("key": (@owner 0))], ret: boolean, replaces: ["containsKey"], },
        { name: "filter", kind: Method, params: [("test": (fn((MapEntry<(@owner 0), (@owner 1)>)) -> boolean))], ret: (Map<(@owner 0), (@owner 1)>), flags: { pure_callback: true }, },
        { name: "mapValues", kind: Method, tparams: ["U"], params: [("f": (fn((@owner 1)) -> (@meth 0)))], ret: (Map<(@owner 0), (@meth 0)>), },
        { name: "forEach", kind: Method, params: [("f": (fn((MapEntry<(@owner 0), (@owner 1)>)) -> void))], ret: void, },
        { name: "from", kind: StaticFn, tparams: ["K", "V"], params: [("entries": (List<(MapEntry<(@meth 0), (@meth 1)>)>))], ret: (Map<(@meth 0), (@meth 1)>), replaces: ["fromEntries"], },
    ]
};
