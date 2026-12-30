//! The facts and functions that a library file declares, as entries to compare with the spec's.

use laros_hir::{
    Body, BodyOwner, ClauseTypes, Expr, ExprId, Item, ItemKind, LibraryFile, LibraryFunction,
    LibraryOwner, Path, Signature, StdKind, TypeRef, TypeRefId,
};
use laros_syntax::parse_file;

use super::entry::{Entry, Param};
use crate::alone::lower_signature_alone;
use crate::fp;

/// What the members of `file` are found through, as an [`Entry`] has it. A file of several types has only the
/// name of their topic, which no member has.
pub(super) fn owner(file: &LibraryFile) -> &'static str {
    match file.owner() {
        LibraryOwner::Std(id) => id.name(),
        LibraryOwner::Nullable => "T?",
        LibraryOwner::AnyValue => "T",
        LibraryOwner::Everywhere => "",
        LibraryOwner::Attributes => "attributes",
        LibraryOwner::Head => "head",
        LibraryOwner::Types(name) | LibraryOwner::Declaration(name) => name,
    }
}

/// The types in `file` whose values have its facts and functions. What a declaration of a project is may be
/// several: a collection and its `Entry`. A module may have a value with functions of its own: `http.browser`.
pub(super) fn owners(file: &LibraryFile) -> Vec<&str> {
    let types = file.items().items.iter();
    let types = types.filter(|it| it.kind().is_type());
    let types = types.map(|it| it.name.as_str());
    if matches!(file.owner(), LibraryOwner::Declaration(_)) {
        return types.collect();
    }
    let values = functions(file).filter_map(|it| function(file, it).receiver);
    let values: Vec<String> = values.collect();
    let of_a_value = types.filter(|it| *it != owner(file) && values.iter().any(|ty| ty == it));
    [owner(file)].into_iter().chain(of_a_value).collect()
}

/// Whether a value of the type `ty` in `file` is what the module's name is by itself: the `Session<T>` of `session`,
/// where the `T` is the project's. The spec writes the functions of one on the module's name.
fn is_the_module(file: &LibraryFile, ty: &str) -> bool {
    let is_a_module = matches!(file.owner(), LibraryOwner::Std(id) if id.kind() == StdKind::Module);
    is_a_module && ty.contains('<')
}

/// The value of the default that `text` writes, as the compiler reads it.
pub(super) fn default_value(text: &str) -> Expr {
    let source = format!("function void f(string option = {text}) {{}}");
    let root = parse_file(&fp("lib/a.lr"), source.as_str()).syntax();
    let function = root.descendants().find_map(BodyOwner::cast);
    let (body, _) = lower_signature_alone(&function.expect("a function"));
    let [(_, value)] = body.signature_entries.param_defaults[..] else {
        panic!("`{text}` is one default");
    };
    default_of(&body, value)
}

/// The default `value`, to compare with one of another body. A part of the value that the function is called on is
/// that part's name alone: the spec writes `d.year`, and the file `date.year`.
fn default_of(body: &Body, value: ExprId) -> Expr {
    let value = &body.exprs[value];
    if let Expr::Field { name, .. } = value {
        return Expr::Path(Path::single(name.clone()));
    }
    value.clone()
}

/// `name` with its type `arguments`, as the spec writes a type: `Map<K, T?>`.
fn with_arguments(name: &str, arguments: &[String]) -> String {
    match arguments {
        [] => name.to_owned(),
        _ => format!("{name}<{}>", arguments.join(", ")),
    }
}

/// The type `ty` that the signature `body` writes. The parameters of a callback have `names`, and those of a function
/// inside another type have none.
fn written(body: &Body, ty: TypeRefId, names: &[&str]) -> String {
    let all = |types: &[TypeRefId]| -> Vec<String> {
        types.iter().map(|it| written(body, *it, &[])).collect()
    };
    match &body.types[ty] {
        TypeRef::Named { path, args } => {
            let path: Vec<&str> = path.segments.iter().map(AsRef::as_ref).collect();
            with_arguments(&path.join("."), &all(args))
        }
        TypeRef::Nullable(ty) => {
            let is_a_callback = matches!(body.types[*ty], TypeRef::Function { .. });
            let ty = written(body, *ty, &[]);
            if is_a_callback {
                format!("({ty})?")
            } else {
                ty + "?"
            }
        }
        TypeRef::Function { params, ret } => {
            let params = all(params).into_iter().enumerate();
            let params = params.map(|(at, ty)| match names.get(at) {
                Some(name) => format!("{ty} {name}"),
                None => ty,
            });
            let params: Vec<String> = params.collect();
            format!("({}) => {}", params.join(", "), written(body, *ret, &[]))
        }
        TypeRef::Missing => panic!("a type is lost"),
    }
}

/// The type `item` of `file` with its type parameters, as its declaration's head has it: `Async<T, E, S>`.
pub(super) fn head(file: &LibraryFile, item: &Item) -> String {
    let (body, _) = file.signature(&item.key).expect("its signature body");
    let params: Vec<String> = body.type_params.iter().map(ToString::to_string).collect();
    let is_the_facts = file.facts().is_some_and(|facts| facts.key == item.key);
    let name = if is_the_facts {
        owner(file)
    } else {
        item.name.as_str()
    };
    with_arguments(name, &params)
}

/// The fields of the record `item` in `file`.
pub(super) fn fields(file: &LibraryFile, item: &Item) -> Vec<Param> {
    let (body, _) = file.signature(&item.key).expect("its signature body");
    let fields = body.fields.iter().zip(&body.signature_types.fields);
    let fields = fields.map(|(local, ty)| {
        let mut defaults = body.signature_entries.field_defaults.iter();
        let default = defaults.find(|(of, _)| of == local);
        Param {
            name: body.locals[*local].name.to_string(),
            ty: Some(written(body, *ty, &[])),
            default: default.map(|&(_, value)| default_of(body, value)),
            takes_the_position: false,
        }
    });
    fields.collect()
}

/// The functions of `file` itself. Those of an interface are a part of its declaration.
pub(super) fn functions(file: &LibraryFile) -> impl Iterator<Item = &LibraryFunction> {
    let all = file.functions().iter();
    all.filter(|it| it.key.container.is_none())
}

/// What `file` declares that code reads on the name of its type or module: `Instant.epoch`.
pub(super) fn constants(file: &LibraryFile) -> impl Iterator<Item = Entry> {
    let all = file.items().items.iter();
    let all = all.filter(|it| it.kind() == ItemKind::Constant);
    all.map(|item| {
        let (body, _) = file.signature(&item.key).expect("its signature body");
        let ty = body.signature_types.declared.expect("its type");
        Entry {
            owner: owner(file).to_owned(),
            name: item.name.to_string(),
            returns: Some(written(body, ty, &[])),
            ..Entry::default()
        }
    })
}

/// The facts and constants of `file` and then its functions, in written order.
pub(super) fn entries(file: &LibraryFile) -> Vec<Entry> {
    let mut all = Vec::new();
    let types = owners(file).into_iter();
    let records = types.filter_map(|name| Some((name, file.facts().or(file.type_named(name))?)));
    for (name, record) in records {
        let receiver = head(file, record);
        all.extend(fields(file, record).into_iter().map(|field| Entry {
            owner: name.to_owned(),
            receiver: Some(receiver.clone()),
            name: field.name,
            returns: field.ty,
            ..Entry::default()
        }));
    }
    all.extend(constants(file));
    all.extend(functions(file).map(|it| function(file, it)));
    all
}

pub(super) fn function(file: &LibraryFile, function: &LibraryFunction) -> Entry {
    let item = file.items().find_item(&function.key).expect("its item");
    let Signature::Function(signature) = &item.signature else {
        panic!("a function has a function's signature");
    };
    let (body, _) = file.signature(&function.key).expect("its signature body");
    let types = &body.signature_types;
    let mut params = Vec::new();
    for ((param, local), ty) in signature.params.iter().zip(&body.params).zip(&types.params) {
        let mut defaults = body.signature_entries.param_defaults.iter();
        let default = defaults.find(|(of, _)| of == local);
        assert_eq!(param.has_default, default.is_some(), "{}", param.name);
        let takes = param.params.iter().flatten();
        let takes: Vec<&str> = takes.map(|it| it.name.as_str()).collect();
        let ty = written(body, *ty, &takes);
        params.push(Param {
            name: param.name.to_string(),
            takes_the_position: takes.len() == 2 && ty.contains(", number "),
            ty: Some(ty),
            default: default.map(|&(_, value)| default_of(body, value)),
        });
    }
    let takes_many = function.takes_many.then(|| {
        let mut many = params.pop().expect("a parameter for all of them");
        let ty = many.ty.as_deref().and_then(|it| it.strip_prefix("List<"));
        let ty = ty.and_then(|it| it.strip_suffix('>')).map(str::to_owned);
        assert!(ty.is_some(), "{} has a list for them", item.name);
        // `math.max(T a, T b, @many List<T> others)`: more of the same.
        if let Some(before) = params.last() {
            assert_eq!(ty, before.ty, "{}", item.name);
        }
        many.ty = ty;
        many
    });
    let told = params.iter().chain(&takes_many);
    let told: Vec<&str> = told.filter_map(|it| it.ty.as_deref()).collect();
    let told = told.join(" ");
    let told: Vec<&str> = told.split(|c: char| !c.is_alphanumeric()).collect();
    let mut type_args: Vec<String> = signature
        .type_params
        .iter()
        .map(ToString::to_string)
        .collect();
    type_args.retain(|name| !told.contains(&name.as_str()));
    let asks = match &types.clauses[..] {
        [] => None,
        [ClauseTypes::Where(constraints)] if constraints.len() == 1 => {
            let [param, asked] = [constraints[0].param, constraints[0].interface];
            let [param, asked] = [param, asked].map(|ty| written(body, ty, &[]));
            Some(format!("{param} is {asked}"))
        }
        clauses => panic!("{} has one constraint at most: {clauses:?}", item.name),
    };
    let receiver = function
        .on_a_value
        .then(|| params.remove(0).ty.expect("a type"))
        .filter(|ty| !is_the_module(file, ty));
    Entry {
        row: String::new(),
        owner: owner(file).to_owned(),
        receiver,
        name: item.name.to_string(),
        type_args: type_args.join(", "),
        returns: types.returns.map(|it| written(body, it, &[])),
        params: Some(params),
        takes_many,
        updates: function.marks.updates.as_ref().map(ToString::to_string),
        asks,
        is_for_servers: false,
        is_for_tests: function.marks.is_for_tests,
    }
}
