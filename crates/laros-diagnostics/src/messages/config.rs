//! The settings of `app.config.lr`. Which there are, and what each takes.

messages! {
    G001 {
        Near {
            holes: [block, name, near],
            text: "`«block»` doesn't have a setting called `«name»`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»` in place of the name",
        }
        OtherToolsName {
            holes: [name, ours, example],
            text: "Laros calls this setting `«ours»`, not `«name»`",
            help: ["Use that name instead, for example: `«example»`."],
        }
        ComesClosest {
            holes: [name, ours, example],
            text: "Laros doesn't have a setting called `«name»`",
            help: ["What comes closest is `«ours»`, for example: `«example»`."],
        }
        NoneLikeIt {
            holes: [name, names],
            text: "`config` doesn't have a setting called `«name»`",
            help: [
                "To set something about your app, pick one of the settings that Laros has: «names».",
                "To read a value of your own from the environment, list it in the `env` block with its type, for example: `env { string databaseUrl }`.",
                "To keep a value that never changes, like a text or a price, put it in the file that uses it.",
            ],
        }
        NoneLikeItInABlock {
            holes: [block, name, names],
            text: "`«block»` doesn't have a setting called `«name»`",
            help: ["You can use these here: «names»."],
        }
        OnlyOne {
            holes: [block, name, only],
            text: "`«block»` doesn't have a setting called `«name»`",
            help: ["The only one you can use here is `«only»`."],
        }
    }
    G002 {
        OneHome {
            holes: [name, home, example],
            text: "`«name»` goes inside `«home»`",
            help: ["Move it there, for example: `«example»`."],
        }
        Packages {
            holes: [],
            text: "`packages` goes inside another block, and several of them have it",
            help: [
                "To name the packages that talk to your database, put it in `db`, for example: `db { packages: [\"drizzle-orm\"] }`.",
                "To name the packages that call an outside service, put it in that `Destination`, for example: `Destination { url: \"https://api.stripe.com\", packages: [\"stripe\"] }`.",
                "To allow an outside address only on pages with a certain package, put it in that `Allow`, for example: `Allow { images: [\"https://tile.openstreetmap.org\"], packages: [\"leaflet\"] }`.",
            ],
        }
        Url {
            holes: [],
            text: "`url` goes inside another block, and several of them have it",
            help: [
                "To say where your own app is, use `publicUrl`, for example: `publicUrl: \"https://todos.example\"`.",
                "To say where an outside service is, put it in a `Destination`, for example: `Destination { url: \"https://api.stripe.com\" }`.",
                "To say where your Redis server is, put it in `Redis`, for example: `storage: Redis(env.cacheRedisUrl)`.",
            ],
        }
        Name {
            holes: [],
            text: "`name` goes inside another block, and several of them have it",
            help: [
                "To name your app, put it in `app`, for example: `app { name: \"Asha's Shop\", icon: appIcon }`.",
                "To send a service its key in a header, put it in `Header`, for example: `credentials: Header(name: \"X-Api-Key\", value: env.ratesKey)`.",
                "To send a service its key in the address, put it in `Query`, for example: `credentials: Query(name: \"key\", value: env.mapsKey)`.",
            ],
        }
        Value {
            holes: [],
            text: "`value` goes inside another block, and several of them have it",
            help: [
                "To send a service its key as a bearer token, use `Bearer`, for example: `credentials: Bearer(env.ratesKey)`.",
                "To send it in another header, use `Header`, for example: `credentials: Header(name: \"X-Api-Key\", value: env.ratesKey)`.",
                "To send it in the address, use `Query`, for example: `credentials: Query(name: \"key\", value: env.mapsKey)`.",
            ],
        }
        Instances {
            holes: [],
            text: "`instances` goes inside another block, and several of them have it",
            help: [
                "To run several copies on your own server, put it in `Node`, for example: `target: Node(instances: 3)`.",
                "To describe a host that Laros doesn't know, put it in `Custom` with the host's other settings, for example: `instances: Many`.",
            ],
        }
        Proxies {
            holes: [],
            text: "`proxies` goes inside another block, and several of them have it",
            help: [
                "For your own server, put it in `Node`, for example: `target: Node(proxies: 1)`.",
                "For a host that Laros doesn't know, put it in `Custom`, with the host's other settings, for example: `proxies: 1`.",
            ],
        }
        Variable {
            holes: [name],
            text: "`«name»` is an environment variable, so it goes inside `env`",
            help: ["Move it there, for example: `env { string databaseUrl }`. If you already have an `env` block, use that one."],
        }
        EnvBlock {
            holes: [],
            text: "`env` goes directly inside `config`, not inside another block",
            help: ["Move it out, for example: `config { env { string databaseUrl } }`."],
        }
    }
    G003 {
        Value {
            holes: [name, takes, example],
            text: "`«name»` needs «takes»",
            help: ["For example: `«example»`."],
        }
        InQuotes {
            holes: [name, value],
            text: "`«name»` doesn't need quotes around its value",
            help: ["Take them off: `«value»`."],
            quick_fix: 0 => "takes the quotes off",
        }
        ColonBeforeABlock {
            holes: [name, example],
            text: "`«name»` is a block, and a block doesn't have a `:` in front",
            help: ["Take out the `:`, for example: `«example»`."],
            quick_fix: 0 => "takes out the `:`",
        }
        ValueForABlock {
            holes: [name, example],
            text: "`«name»` needs braces with its settings in them",
            help: ["For example: `«example»`."],
        }
        NoName {
            holes: [name, example],
            text: "Each setting of `«name»` needs its name in front",
            help: ["For example: `«example»`."],
        }
        Secret {
            holes: [],
            text: "This is a secret, and secrets don't belong in this file",
            help: ["Put it in an environment variable. List the variable in the `env` block, for example: `@masked string ratesKey`. Then write `env.ratesKey` here."],
        }
        PublicKey {
            holes: [name],
            text: "`«name»` has to come from an environment variable",
            help: ["List the variable in the `env` block, for example: `public string pushPublicKey`. Then write `env.pushPublicKey` here."],
        }
        Picture {
            holes: [name],
            text: "`«name»` needs the picture itself, not its path",
            help: ["Import the picture at the top of the file, for example: `import appIcon from \"./app-icon.png\"`. Then write the name you gave it here, without quotes: `appIcon`."],
        }
        NoPng {
            holes: [name, file],
            text: "`«name»` needs a PNG picture, and `«file»` isn't one",
            help: ["Save your icon as a square PNG, at least 512 pixels wide, and import that file, for example: `import appIcon from \"./app-icon.png\"`."],
        }
    }
    G004 {
        Setting {
            holes: [name],
            text: "`«name»` isn't in this version of Laros yet",
            help: ["Take it out for now. It's planned for a later one."],
        }
        Fonts {
            holes: [],
            text: "`fonts` isn't in this version of Laros yet",
            help: ["It's planned for a later one. Until then, put the files in `static/`, and write an `@font-face` for each in `app.css`."],
        }
        Languages {
            holes: [name],
            text: "`«name»` isn't in this version of Laros yet",
            help: ["It's planned for a later one. For now, an app has one language."],
        }
        Environments {
            holes: [name],
            text: "`«name»` isn't in this version of Laros yet",
            help: ["It's planned for a later one. Until then, use variables in `env` for what's different."],
        }
        Breaker {
            holes: [],
            text: "`breaker` isn't in this version of Laros yet",
            help: ["It's planned for a later one. Until then, Laros tries a call again by itself until its time is up."],
        }
        TargetOnNode {
            holes: [name],
            text: "Laros can't build for `«name»` yet",
            help: ["It's planned for a later version. Until then, use `Custom(…)`. That works where your host runs Node 26 or newer."],
        }
        TargetOfItsOwn {
            holes: [name],
            text: "Laros can't build for `«name»` yet",
            help: ["It's planned for a later version. Until then, choose a host that runs Node 26, for example: `target: Node(port: 3000)` for your own server, or `target: Vercel(plan: Hobby)`."],
        }
    }
    G005 {
        holes: [name, example],
        text: "`«name»` can't come from an environment variable",
        help: ["Laros needs it when it builds your app, so write the value itself here, for example: `«example»`."],
    }
    G006 {
        Masked {
            holes: [variable],
            text: "`«variable»` is used as a secret, so it needs `@masked`",
            help: ["In the `env` block, write `@masked string «variable»`. That keeps it out of your logs."],
            quick_fix: 0 => "writes it in front of the variable's type, where no other word stands there",
        }
        Public {
            holes: [variable],
            text: "Pages use `«variable»`, so it needs `public` in front",
            help: ["In the `env` block, write `public string «variable»`. Without that, only the server can read it."],
            quick_fix: 0 => "writes it in front of the variable's type, where no other word stands there",
        }
        PublicWhileBuilding {
            holes: [variable],
            text: "Laros needs `publicUrl` when it builds your app, so `«variable»` needs `public` in front",
            help: ["In the `env` block, write `public string «variable»`, and set the variable where you build."],
            quick_fix: 0 => "writes it in front of the variable's type, where no other word stands there",
        }
        Type {
            holes: [name, r#type, variable],
            text: "`«name»` needs a `«type»`, and `«variable»` isn't one",
            help: ["In the `env` block, write `«type» «variable»`."],
            quick_fix: 0 => "writes that type in place of the variable's own",
        }
    }
    G007 {
        holes: [name, missing, example],
        text: "`«name»` doesn't work without «missing»",
        help: ["Add what's missing, for example: `«example»`."],
    }
    G008 {
        List {
            holes: [r#type],
            text: "An environment variable is always one piece of text, so it can't be a `«type»`",
            help: [
                "For a single value, use a type like `string`, `number` or `boolean`, for example: `string host`.",
                "For several values, use a `string` and take it apart where you need it, for example: `env.hosts.split(\",\")`.",
            ],
        }
        Other {
            holes: [r#type],
            text: "Laros can't read a `«type»` from an environment variable",
            help: [
                "For a value of its own, use a type like `string`, `number` or `boolean`, for example: `string host`. You can turn it into something else where you need it.",
                "For one of a few fixed words, make a `union` in another file, and import it here, for example: `union Mode = Dev | Prod`.",
            ],
        }
    }
    G009 {
        NoFallback {
            holes: [],
            text: "`offline` needs a `fallback` when it's on",
            help: ["Some pages can't open without a connection, and people see this page instead. Add it, for example: `offline { enabled: true, fallback: \"/offline\" }`."],
        }
        NoServer {
            holes: [name],
            text: "`«name»` only works on a server, and `target: Static` doesn't have one",
            help: [
                "To host your app without a server, take `«name»` out.",
                "To keep `«name»`, choose a target with a server, for example: `target: Node(port: 3000)`.",
            ],
        }
        KeyAndPackages {
            holes: [],
            text: "`credentials` and `packages` don't go together, because a package makes its own calls, and Laros can't add your key to them",
            help: [
                "If the package calls this service, take `credentials` out, and give the key to the package, for example: `Stripe(env.stripeKey)`.",
                "If you call it yourself with `http`, take `packages` out.",
            ],
        }
        OneRedis {
            holes: [],
            text: "`storage` and `coordination` can't share one Redis",
            help: ["A cache may throw things away when it's full, and what `coordination` keeps must never get lost. Give each its own, for example: `storage: Redis(env.cacheRedisUrl)` and `coordination: Redis(env.coordinationRedisUrl)`."],
        }
    }
    S190 {
        Config {
            holes: [],
            text: "Your settings go inside a `config { … }` block",
            help: ["Write the word `config`, and put them between its braces, for example: `config { target: Node(port: 3000) }`."],
        }
        ConfigWithASign {
            holes: [sign],
            text: "`config` has its `{` right after it",
            help: ["Take out the `«sign»`, for example: `config { target: Node(port: 3000) }`."],
            quick_fix: 0 => "takes it out, a `(` together with its `)`",
        }
        ConfigAndSomethingElse {
            holes: [],
            text: "This file only holds your settings, so apart from imports and tests, nothing goes beside `config { … }`",
            help: [
                "To use a value in your settings, write it right where it's needed, for example: `publicUrl: \"https://todos.example\"`.",
                "To read a value from the environment, list it in the `env` block, for example: `env { string databaseUrl }`.",
                "To use a plugin, put it in `vite`, for example: `vite { plugins: [tailwindcss()] }`.",
                "To use this somewhere else in your app, move it to a file of its own.",
            ],
        }
        SecondConfig {
            holes: [],
            text: "There's already a `config` block above, and the file can only have one",
            help: ["Move these settings into the first one."],
        }
        Tokens {
            holes: [],
            text: "Your colors, sizes and other tokens go inside a `tokens { … }` block",
            help: ["Write the word `tokens`, and put them between its braces, for example: `tokens { color { brand: \"#0a7\" } }`."],
        }
        SecondTokens {
            holes: [],
            text: "There's already a `tokens` block above, and the file can only have one",
            help: [
                "If they belong together, move these into the first one.",
                "For other colors in the dark, write a theme, for example: `theme Dark { color { brand: \"#0fa\" } }`.",
            ],
        }
        Group {
            holes: [],
            text: "Each of your colors, sizes and other tokens goes into a group inside `tokens`",
            help: ["Put it in one, for example: `tokens { color { brand: \"#0a7\" } }`."],
        }
        GroupInAGroup {
            holes: [],
            text: "A group of tokens can't hold another group",
            help: ["Put its name in front of each of its tokens, for example: `gray100: \"#f3f4f6\"`."],
        }
    }
}
