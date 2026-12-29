//! Every setting of `app.config.lr`, one row each, from API reference → 17. Configuration, setting by
//! setting, 15.2 Offline start, 15.5 Web push, 15.6 The installed app and 18.1 Targets. It's data and
//! names nothing else of the crate, so whatever reads it, the errors, the editor or the
//! documentation, says the same.
//!
//! A row stands under the block it's written in: `config`, a setting's own block, or the built-in value
//! it's a field or an argument of, like `Destination` or `Node`. It reads:
//!
//! ```text
//! name: what it takes, its default, V1 or Later, env "what a variable for it is declared as";
//!     "an example, from the top of config", "What it's for.", [names other tools have for it];
//! ```
//!
//! **An example has everything that its block requires**, so whoever copies it has no error.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{G002, G003, G004, G006};

use super::Default::{Is, Leading, Nothing, Required};
use super::SettingRow;
use super::Status::{Later, V1};
use super::Takes::{
    Address, Block, Boolean, Case, Colour, Contact, Count, DestinationName, EnvBlock, FilledText,
    Host, Image, Key, Language, Lasting, Link, List, Null, OneOf, Or, Path, Percent, Plugins,
    Preset, ProjectPath, Reasons, Record, Size, StoreAddress, Text, TextUpTo, Url, Whole,
    WithNames,
};

macro_rules! settings {
    ($($block:ident {
        $($name:ident: $takes:expr, $default:expr, $status:ident $(, env $env:literal)?;
            $example:expr, $about:literal $(, [$($elsewhere:literal),+])?;)*
    })*) => {
        /// The rows, a block's together.
        pub const SETTINGS: &[SettingRow] = &[$($(SettingRow {
            block: stringify!($block),
            name: stringify!($name),
            takes: $takes,
            default: $default,
            status: $status,
            env: settings!(@env $($env)?),
            example: $example,
            about: $about,
            elsewhere: &[$($($elsewhere),+)?],
        },)*)*];
    };
    (@env) => { None };
    (@env $env:literal) => { Some($env) };
}

/// The message with this name in it.
type Says = fn(&str) -> Message;

const NAMES: &str = "a list of names in quotes";
const HOSTS: &str = "a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`";
const HOSTS_AND_FILES: &str = "a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`. `\"data:\"` and `\"blob:\"` work too";
const HOSTS_AND_DATA: &str = "a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`. `\"data:\"` works too";
const HOSTS_AND_HASHES: &str = "a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`. `\"sha256-…\"` works too";
pub(super) const LEVELS: &[&str] = &["Debug", "Info", "Warn", "Error"];

settings! {
    config {
        target: OneOf(&["Node(…)", "Vercel(…)", "Static", "Custom(…)"]), Is("Node()"), V1;
            "target: Vercel(plan: Hobby)",
            "The host you deploy to.", ["adapter", "platform", "preset", "deploy"];
        publicUrl: Address, Nothing, V1, env "public string";
            "publicUrl: \"https://todos.example\"",
            "Your app's public address, for every full link that the app writes.",
            ["site", "siteUrl", "baseUrl", "baseURL", "metadataBase", "origin"];
        locales: Block, Nothing, V1;
            "locales { default: \"en\" }",
            "The app's language.", ["i18n", "locale", "lang", "language"];
        runtimeText: Block, Nothing, V1;
            "runtimeText { failed: \"Something broke.\" }",
            "Your own words for the few texts that the runtime shows.", ["messages"];
        app: Block, Nothing, V1;
            "app { name: \"Asha's Shop\", icon: appIcon }",
            "The installed app's name, icon and colours.", ["manifest", "pwa", "webmanifest"];
        push: Block, Nothing, V1;
            "push { contact: \"mailto:ops@shop.example\", publicKey: env.pushPublicKey, privateKey: env.pushPrivateKey }",
            "Web push: its keys, and who to reach about it.", ["vapid", "webPush"];
        env: EnvBlock, Nothing, V1;
            "env { string databaseUrl }",
            "The environment variables that the app reads, each with its type.",
            ["runtimeConfig", "environment", "variables", "envSchema"];
        db: Block, Nothing, V1;
            "db { packages: [\"drizzle-orm\"] }",
            "Your database packages, which only files in db/ may call.", ["database", "datasource"];
        packagePlaces: WithNames(&PLACES), Nothing, V1;
            "packagePlaces { \"tiny-id\": [Browser, Worker] }",
            "Where a package can run, for one whose build the toolchain can't read.",
            ["transpilePackages", "optimizeDeps"];
        destinations: WithNames(&Record("Destination")), Nothing, V1;
            "destinations { stripe: Destination { url: \"https://api.stripe.com\" } }",
            "The outside services that server code calls.", ["services", "remotes"];
        storage: OneOf(&["Memory(…)", "Redis(…)"]), Is("Memory"), V1;
            "storage: Redis(env.cacheRedisUrl)",
            "The server's cache.", ["cache", "cacheHandler", "kv"];
        coordination: OneOf(&["Memory", "Redis(…)"]), Is("Memory"), V1;
            "coordination: Redis(env.coordinationRedisUrl)",
            "The store for what must happen once, like saves and schedules, and for rate limits.",
            ["queue", "rateLimit"];
        idempotency: Block, Nothing, V1;
            "idempotency { retention: 48h }",
            "How long a save's answer is kept.";
        cookies: Block, Nothing, V1;
            "cookies { passphrases: [env.cookiePassphrase] }",
            "What seals the app's cookies.", ["cookie", "session", "sessions"];
        auth: Block, Nothing, V1;
            "auth { login: \"/login\" }",
            "Where someone signs in.", ["authentication"];
        redirects: WithNames(&Link), Nothing, V1;
            "redirects { \"/old-blog/[slug]\": \"/blog/[slug]\" }",
            "Permanent redirects, from one path to another.", ["redirect", "rewrites"];
        navigation: Block, Nothing, V1;
            "navigation { keptPages: 5 }",
            "How the browser goes from page to page.", ["router"];
        offline: Block, Nothing, V1;
            "offline { enabled: true, fallback: \"/offline\" }",
            "Whether the app starts without a connection.", ["serviceWorker", "workbox"];
        contentPolicy: WithNames(&Record("Allow")), Nothing, V1;
            "contentPolicy { tiles: Allow { images: [\"https://tile.openstreetmap.org\"] } }",
            "The outside hosts that a page may reach.",
            ["csp", "contentSecurityPolicy", "headers", "security"];
        budgets: Block, Nothing, V1;
            "budgets { labelCombinations: 200 }",
            "What a metric may cost.";
        observability: Block, Nothing, V1;
            "observability { sampling: 10pct }",
            "Logs, traces and metrics.", ["logging", "logger", "telemetry", "tracing"];
        vite: Block, Nothing, V1;
            "vite { plugins: [tailwindcss()] }",
            "Vite plugins, for the build.", ["vitePlugins", "webpack", "rollupOptions"];
        serverFiles: List(&ProjectPath, "a list of files or folders of your project, each in quotes"), Is("[]"), V1;
            "serverFiles: [\"drizzle\"]",
            "Files that the server reads from disk while it runs.",
            ["includeFiles", "outputFileTracingIncludes"];
        versioning: Block, Nothing, Later;
            "versioning { window: 24h }", "Older builds, kept for tabs that are still open.";
        fonts: WithNames(&List(&Whole(1, Some(1000)), "a list of weights")), Nothing, Later;
            "fonts { Inter: [400, 700] }", "Fonts downloaded when you build.";
        production: Block, Nothing, Later;
            "production { }", "Settings for the production build alone.";
        development: Block, Nothing, Later;
            "development { }", "Settings for development alone.";
    }

    // The targets that ship later. Those of v1 are the cases of `target`.
    target {
        Bun: Case, Nothing, Later; "target: Bun", "A server you run on Bun.";
        Deno: Case, Nothing, Later; "target: Deno", "A server you run on Deno.";
        Cloudflare: Case, Nothing, Later; "target: Cloudflare", "Cloudflare's Workers.";
        Netlify: Case, Nothing, Later; "target: Netlify", "Netlify's functions and CDN.";
        AWS: Case, Nothing, Later; "target: AWS", "Amazon's functions and CDN.";
    }
    Node {
        port: Whole(1, Some(65535)), Is("3000"), V1, env "number";
            "target: Node(port: 3000)", "The port that the server listens on.", ["PORT"];
        instances: Whole(1, None), Is("1"), V1;
            "target: Node(instances: 3)", "How many copies of the server run.", ["replicas"];
        proxies: Or(&Whole(0, None), &Text), Nothing, V1;
            "target: Node(proxies: 1)",
            "How many proxies stand in front of the server, or the header that names the caller's address.",
            ["trustProxy"];
    }
    Vercel {
        plan: OneOf(&["Hobby", "Pro", "Enterprise"]), Required, V1;
            "target: Vercel(plan: Hobby)", "Your plan at Vercel, which sets the limits.";
    }
    Custom {
        preset: Preset, Required, V1;
            CUSTOM,
            "Your Nitro preset.";
        instances: Or(&Whole(1, None), &OneOf(&["Many"])), Required, V1;
            CUSTOM, "How many copies of the server run.";
        proxies: Or(&Whole(0, None), &Text), Nothing, V1;
            CUSTOM_WITH_PROXIES,
            "How many proxies stand in front of the server, or the header that names the caller's address.";
        cdn: OneOf(&["NoCdn", "Cdn(…)"]), Required, V1;
            CUSTOM, "Whether a CDN stands in front of the server.";
        stream: Boolean, Required, V1;
            CUSTOM, "Whether the host can send a page in parts.";
        timeLimit: Or(&Lasting(0, "0s"), &Null), Required, V1;
            CUSTOM, "How long one request may run.", ["maxDuration"];
        requestBody: Or(&Size, &Null), Required, V1;
            CUSTOM, "The largest request that the host takes.",
            ["bodySizeLimit", "bodyLimit"];
        nodeApis: Boolean, Required, V1;
            CUSTOM, "Whether Node's own APIs work there.";
        scheduledJobs: Boolean, Required, V1;
            CUSTOM, "Whether the host runs jobs on a schedule.";
    }
    Cdn {
        purgeByTag: Boolean, Required, V1;
            CUSTOM, "Whether the CDN drops copies by their tag.";
    }

    locales {
        default: Language, Is("\"en\""), V1;
            "locales { default: \"hi\" }", "The app's one language.",
            ["defaultLocale", "fallbackLng", "fallback"];
        supported: List(&Text, "a list of languages in quotes"), Is("[]"), Later;
            "locales { supported: [\"en\", \"hi\"] }", "The languages that the app is translated into.",
            ["locales", "languages"];
        missing: OneOf(&["BuildFails", "BuildWarns"]), Is("BuildFails"), Later;
            "locales { missing: BuildWarns }", "What a missing translation does.";
    }
    runtimeText {
        failed: FilledText, Nothing, V1; "runtimeText { failed: \"Something broke.\" }",
            "Shown where a part of a page failed.";
        reference: FilledText, Nothing, V1; "runtimeText { reference: \"Reference\" }",
            "Shown before an error's reference.";
        notFound: FilledText, Nothing, V1; "runtimeText { notFound: \"No such page.\" }",
            "The runtime's 404 page.";
        forbidden: FilledText, Nothing, V1; "runtimeText { forbidden: \"This page isn't yours.\" }",
            "The runtime's 403 page.";
        serverError: FilledText, Nothing, V1; "runtimeText { serverError: \"Try again soon.\" }",
            "The runtime's 500 page.";
        formNotSent: FilledText, Nothing, V1; "runtimeText { formNotSent: \"Nothing was saved.\" }",
            "Shown when a form couldn't be sent.";
        recoverNotice: FilledText, Nothing, V1; "runtimeText { recoverNotice: \"This signs you out.\" }",
            "What clearing the browser removes.";
        recover: FilledText, Nothing, V1; "runtimeText { recover: \"Clear this browser\" }",
            "The button that clears the browser.";
        recovered: FilledText, Nothing, V1; "runtimeText { recovered: \"Cleared.\" }",
            "Shown once the browser is cleared.";
        conflict: FilledText, Nothing, V1; "runtimeText { conflict: \"Someone changed this.\" }",
            "Shown at a field that changed while it was edited.";
        tooShort: Or(&FilledText, &OneOf(PLURAL)), Nothing, V1; "runtimeText { tooShort: \"Write more.\" }",
            "Shown at a text with too few characters.";
        tooLong: Or(&FilledText, &OneOf(PLURAL)), Nothing, V1; "runtimeText { tooLong: \"Write less.\" }",
            "Shown at a text with too many characters.";
        tooFew: Or(&FilledText, &OneOf(PLURAL)), Nothing, V1; "runtimeText { tooFew: \"Choose more.\" }",
            "Shown where too few are chosen.";
        tooMany: Or(&FilledText, &OneOf(PLURAL)), Nothing, V1; "runtimeText { tooMany: \"Choose fewer.\" }",
            "Shown where too many are chosen.";
        notAnEmail: FilledText, Nothing, V1; "runtimeText { notAnEmail: \"Write an email address.\" }",
            "Shown at a text that's no email address.";
        notAnId: FilledText, Nothing, V1; "runtimeText { notAnId: \"This isn't an id.\" }",
            "Shown at a text that's no id.";
        fileTooLarge: FilledText, Nothing, V1; "runtimeText { fileTooLarge: \"Choose a smaller file.\" }",
            "Shown at a file that's too large.";
        wrongFileType: FilledText, Nothing, V1; "runtimeText { wrongFileType: \"Choose a picture.\" }",
            "Shown at a file of the wrong kind.";
        filesTooLarge: FilledText, Nothing, V1; "runtimeText { filesTooLarge: \"Choose fewer files.\" }",
            "Shown at files that are too large together.";
        tooLarge: FilledText, Nothing, V1; "runtimeText { tooLarge: \"This is too much to send.\" }",
            "Shown at a form that's too large.";
        notReadable: FilledText, Nothing, V1; "runtimeText { notReadable: \"Check this field.\" }",
            "Shown at a field that can't be read.";
        required: FilledText, Nothing, V1; "runtimeText { required: \"Fill this in.\" }",
            "Shown at a field that's left empty.";
    }
    plural {
        count: Count, Leading, V1; A_PLURAL, "The number that picks the form: the value of the text.";
        zero: FilledText, Nothing, V1; A_PLURAL, "The text for 0, in a language that has a form for it.";
        one: FilledText, Nothing, V1; A_PLURAL, "The text for 1, or for every number that a language treats like it.";
        two: FilledText, Nothing, V1; A_PLURAL, "The text for 2, in a language that has a form for it.";
        few: FilledText, Nothing, V1; A_PLURAL, "The text for a few, in a language that has a form for it.";
        many: FilledText, Nothing, V1; A_PLURAL, "The text for many, in a language that has a form for it.";
        other: FilledText, Required, V1; A_PLURAL, "The text for every other number.";
    }
    app {
        name: Text, Required, V1;
            "app { name: \"Asha's Shop\", icon: appIcon }", "The app's name.";
        shortName: Or(&TextUpTo(12), &Null), Is("null"), V1;
            "app { name: \"Asha's Shop\", icon: appIcon, shortName: \"Shop\" }", "The name under the icon.", ["short_name"];
        description: Or(&Text, &Null), Is("null"), V1;
            "app { name: \"Asha's Shop\", icon: appIcon, description: \"Fresh bread, every day.\" }", "What the app is, in a sentence.";
        icon: Image, Required, V1;
            "app { name: \"Asha's Shop\", icon: appIcon }",
            "The app's icon: a square PNG, at least 512 pixels wide.", ["icons", "favicon"];
        themeColor: Colour, Is("\"#ffffff\""), V1;
            "app { name: \"Asha's Shop\", icon: appIcon, themeColor: \"#1a1a1a\" }", "The title bar's colour.", ["theme_color"];
        backgroundColor: Colour, Is("\"#ffffff\""), V1;
            "app { name: \"Asha's Shop\", icon: appIcon, backgroundColor: \"#ffffff\" }", "The colour behind the icon at the start.",
            ["background_color"];
        display: OneOf(&["Standalone", "MinimalUi", "Browser"]), Is("Standalone"), V1;
            "app { name: \"Asha's Shop\", icon: appIcon, display: MinimalUi }", "How the installed app opens.";
        start: Path, Is("\"/\""), V1;
            "app { name: \"Asha's Shop\", icon: appIcon, start: \"/todos\" }", "The page that the installed app opens on.",
            ["start_url", "startUrl"];
        maskableIcon: Or(&Image, &Null), Is("null"), V1;
            "app { name: \"Asha's Shop\", icon: appIcon, maskableIcon: roundIcon }", "An icon that the system may cut to its own shape.";
    }
    push {
        contact: Contact, Required, V1;
            PUSH,
            "Who the push services can reach.", ["subject", "email", "mailto"];
        publicKey: Key, Required, V1, env "public string";
            PUSH,
            "The public key, which pages hold.", ["vapidPublicKey", "applicationServerKey"];
        privateKey: Key, Required, V1, env "@masked string";
            PUSH,
            "The private key.", ["vapidPrivateKey"];
        services: List(&Host(&[]), HOSTS), Is("[]"), V1, env "string";
            PUSH_WITH_SERVICES,
            "Push services besides those of the supported browsers.";
    }
    db {
        packages: List(&Text, NAMES), Is("[]"), V1;
            "db { packages: [\"drizzle-orm\"] }", "The database driver and the query builder.";
        databases: Reasons, Is("{}"), V1;
            "db { databases: { \"pg\": \"our own server\" } }",
            "The databases that you trust with personal data, each with the reason.";
    }
    Destination {
        url: Url, Required, V1;
            "destinations { stripe: Destination { url: \"https://api.stripe.com\" } }",
            "The address that its calls start with.", ["baseUrl", "baseURL"];
        credentials: OneOf(CREDENTIALS), Nothing, V1;
            "destinations { rates: Destination { url: \"https://api.rates.example\", credentials: Bearer(env.ratesKey) } }",
            "The key that's sent with your own calls.",
            ["auth", "authorization", "apiKey", "token"];
        timeout: Or(&Lasting(1000, "1s"), &Null), Is("null"), V1;
            "destinations { rates: Destination { url: \"https://api.rates.example\", timeout: 5s } }",
            "The longest that one call may take.";
        packages: List(&Text, NAMES), Is("[]"), V1;
            "destinations { stripe: Destination { url: \"https://api.stripe.com\", packages: [\"stripe\"] } }",
            "The packages that call this service.";
        idempotencyHeader: Or(&Text, &Null), Is("null"), V1;
            "destinations { rates: Destination { url: \"https://api.rates.example\", idempotencyHeader: \"Idempotency-Key\" } }",
            "The header that the service reads a call's key from.";
        breaker: Record("Breaker"), Is("Breaker { failures: 5, cooldown: 30s }"), Later;
            BREAKER,
            "When to stop calling a service that fails.";
    }
    Breaker {
        failures: Whole(1, None), Is("5"), Later; BREAKER, "How many failures in a row open the breaker.";
        cooldown: Lasting(1, "1ms"), Is("30s"), Later; BREAKER, "How long the breaker stays open.";
    }
    Bearer {
        value: Key, Leading, V1, env "@masked string";
            "destinations { rates: Destination { url: \"https://api.rates.example\", credentials: Bearer(env.ratesKey) } }",
            "The key.";
    }
    Basic {
        user: Key, Required, V1, env "@masked string";
            "destinations { rates: Destination { url: \"https://api.rates.example\", credentials: Basic(user: env.ratesUser, password: env.ratesPassword) } }",
            "The user's name.";
        password: Key, Required, V1, env "@masked string";
            "destinations { rates: Destination { url: \"https://api.rates.example\", credentials: Basic(user: env.ratesUser, password: env.ratesPassword) } }",
            "The password.";
    }
    Header {
        name: Text, Required, V1;
            "destinations { rates: Destination { url: \"https://api.rates.example\", credentials: Header(name: \"X-Api-Key\", value: env.ratesKey) } }",
            "The header's name.";
        value: Key, Required, V1, env "@masked string";
            "destinations { rates: Destination { url: \"https://api.rates.example\", credentials: Header(name: \"X-Api-Key\", value: env.ratesKey) } }",
            "The key.";
    }
    Query {
        name: Text, Required, V1;
            "destinations { maps: Destination { url: \"https://api.maps.example\", credentials: Query(name: \"key\", value: env.mapsKey) } }",
            "The parameter's name.";
        value: Key, Required, V1, env "@masked string";
            "destinations { maps: Destination { url: \"https://api.maps.example\", credentials: Query(name: \"key\", value: env.mapsKey) } }",
            "The key.";
    }
    Memory {
        limit: Size, Is("64MB"), V1;
            "storage: Memory(limit: 128MB)", "The most that the cache may hold.";
    }
    Redis {
        url: StoreAddress, Leading, V1, env "@masked string";
            "storage: Redis(env.cacheRedisUrl)", "The server's address.";
    }
    idempotency {
        retention: Lasting(3_600_000, "1h"), Is("24h"), V1;
            "idempotency { retention: 48h }", "How long a save's answer is kept.", ["ttl"];
    }
    cookies {
        passphrases: List(&Key, "a list of variables from `env`, each one a `@masked string`"), Nothing, V1, env "@masked string";
            "cookies { passphrases: [env.cookiePassphrase] }",
            "The first seals a cookie, and every one opens it.",
            ["secret", "secrets", "sessionSecret"];
    }
    auth {
        login: Path, Is("\"/login\""), V1;
            "auth { login: \"/login\" }", "The sign-in page.", ["signIn", "loginUrl", "loginPath"];
    }
    navigation {
        keptPages: Whole(0, Some(10)), Is("3"), V1;
            "navigation { keptPages: 5 }", "How many pages stay in memory for Back.", ["keepAlive"];
        viewTransitions: Boolean, Nothing, Later;
            "navigation { viewTransitions: true }", "An animated change from page to page.",
            ["viewTransition"];
    }
    offline {
        enabled: Boolean, Is("false"), V1;
            "offline { enabled: true, fallback: \"/offline\" }", "Turns offline start on.";
        fallback: Path, Nothing, V1;
            "offline { enabled: true, fallback: \"/offline\" }",
            "The page shown where a page can't start offline.";
    }
    Allow {
        connections: List(&Host(&[]), HOSTS), Is("[]"), V1, env "string";
            "contentPolicy { stripe: Allow { connections: [\"https://api.stripe.com\"] } }",
            "The hosts that code in the page may call.", ["connect", "connectSrc"];
        frames: List(&Host(&[]), HOSTS), Is("[]"), V1, env "string";
            "contentPolicy { stripe: Allow { frames: [\"https://js.stripe.com\"] } }",
            "The hosts that a frame may show.", ["frameSrc"];
        forms: List(&Host(&[]), HOSTS), Is("[]"), V1, env "string";
            "contentPolicy { pay: Allow { forms: [\"https://secure.payments.example\"] } }",
            "The hosts that a form may post to.", ["formAction"];
        images: List(&Host(&["data:", "blob:"]), HOSTS_AND_FILES), Is("[]"), V1, env "string";
            "contentPolicy { tiles: Allow { images: [\"https://tile.openstreetmap.org\"] } }",
            "The hosts that a picture may come from.",
            ["imgSrc", "remotePatterns", "domains"];
        media: List(&Host(&["data:", "blob:"]), HOSTS_AND_FILES), Is("[]"), V1, env "string";
            "contentPolicy { clips: Allow { media: [\"blob:\"] } }",
            "The hosts that sound and video may come from.", ["mediaSrc"];
        fonts: List(&Host(&["data:"]), HOSTS_AND_DATA), Is("[]"), V1, env "string";
            "contentPolicy { type: Allow { fonts: [\"https://fonts.gstatic.com\"] } }",
            "The hosts that a font may come from.", ["fontSrc"];
        styles: List(&Host(&["sha256-"]), HOSTS_AND_HASHES), Is("[]"), V1, env "string";
            "contentPolicy { type: Allow { styles: [\"https://fonts.googleapis.com\"] } }",
            "The hosts that a style sheet may come from.", ["styleSrc"];
        wasm: Boolean, Is("false"), V1;
            "contentPolicy { video: Allow { wasm: true } }", "Whether WebAssembly may run.";
        packages: List(&Text, NAMES), Is("[]"), V1;
            "contentPolicy { tiles: Allow { images: [\"https://tile.openstreetmap.org\"], packages: [\"leaflet\"] } }",
            "The packages whose pages it's for. With none, it's for every page.";
    }
    versioning {
        window: Lasting(0, "0s"), Is("24h"), Later;
            "versioning { window: 24h }", "How long an older build is carried.";
        revoked: List(&Text, "a list of builds in quotes"), Is("[]"), Later;
            "versioning { revoked: [\"b90\"] }", "Builds that are never carried.";
    }
    budgets {
        labelCombinations: Whole(0, None), Is("100"), V1;
            "budgets { labelCombinations: 200 }", "How many combinations of labels a metric may have.";
    }
    observability {
        sampling: Percent, Is("100pct"), V1, env "Percent";
            "observability { sampling: 10pct }", "The share of traces that's kept.",
            ["tracesSampleRate", "sampleRate"];
        logLevel: OneOf(LEVELS), Is("Info"), V1, env "LogLevel";
            "observability { logLevel: Warn }", "The lowest level that's written.",
            ["level", "logging"];
        stripBelow: OneOf(LEVELS), Is("Info"), V1;
            "observability { stripBelow: Debug }",
            "The level below which log calls leave the production build.",
            ["dropConsole", "removeConsole"];
        export: DestinationName, Nothing, V1;
            "observability { export: tracing }",
            "The destination that logs, traces and metrics go to.", ["exporter", "endpoint"];
        reactionMetrics: Boolean, Is("true"), V1;
            "observability { reactionMetrics: false }",
            "Whether the app measures in visitors' browsers.", ["webVitals", "analytics"];
    }
    vite {
        plugins: Plugins, Is("[]"), V1;
            "vite { plugins: [tailwindcss()] }", "Vite plugins, which run when you build.";
    }
}

const BREAKER: &str = "destinations { rates: Destination { url: \"https://api.rates.example\", \
    breaker: Breaker { failures: 5, cooldown: 30s } } }";

/// All that `Custom` needs.
const CUSTOM: &str = "target: Custom(preset: \"./my-host\", instances: Many, \
    cdn: Cdn(purgeByTag: true), stream: true, timeLimit: 60s, requestBody: 10MB, nodeApis: true, \
    scheduledJobs: false)";

/// [`CUSTOM`] with the one that it can do without.
const CUSTOM_WITH_PROXIES: &str = "target: Custom(preset: \"./my-host\", instances: Many, \
    proxies: 1, cdn: Cdn(purgeByTag: true), stream: true, timeLimit: 60s, requestBody: 10MB, \
    nodeApis: true, scheduledJobs: false)";

/// All that `push` needs.
const PUSH: &str = "push { contact: \"mailto:ops@shop.example\", publicKey: env.pushPublicKey, \
    privateKey: env.pushPrivateKey }";

/// [`PUSH`] with the one that it can do without.
const PUSH_WITH_SERVICES: &str = "push { contact: \"mailto:ops@shop.example\", \
    publicKey: env.pushPublicKey, privateKey: env.pushPrivateKey, \
    services: [\"https://push.example.org\"] }";

/// Where a package can run.
const PLACES: super::Takes = List(
    &OneOf(&["Server", "Browser", "Worker"]),
    "a list with `Server`, `Browser` or `Worker` in it",
);

/// The names that other tools have for something else than the setting whose row lists them: that one
/// only comes closest.
pub(super) const ONLY_CLOSE: &[&str] = &[
    "headers",
    "security",
    "rewrites",
    "webpack",
    "rollupOptions",
    "transpilePackages",
    "optimizeDeps",
    "queue",
    "rateLimit",
    "session",
    "sessions",
    "router",
];

/// What's said of a name that several blocks have, where none of them is around it.
pub(super) const IN_SEVERAL_BLOCKS: &[(&str, Says)] = &[
    ("packages", |_| G002::Packages {}.into()),
    ("url", |_| G002::Url {}.into()),
    ("name", |_| G002::Name {}.into()),
    ("value", |_| G002::Value {}.into()),
    ("instances", |_| G002::Instances {}.into()),
    ("proxies", |_| G002::Proxies {}.into()),
];

/// What's said of the settings of a block that ship later, where there's something to do until then.
pub(super) const UNTIL_THEN: &[(&str, &[&str], Says)] = &[
    ("config", &["fonts"], |_| G004::Fonts {}.into()),
    ("config", &["production", "development"], |name| {
        G004::Environments { name }.into()
    }),
    ("locales", &["supported", "missing"], |name| {
        G004::Languages { name }.into()
    }),
    ("Destination", &["breaker"], |_| G004::Breaker {}.into()),
    // Their runtime isn't Node, which `Custom` needs.
    ("target", &["Bun", "Deno", "Cloudflare"], |name| {
        G004::TargetOfItsOwn { name }.into()
    }),
    ("target", &["Netlify", "AWS"], |name| {
        G004::TargetOnNode { name }.into()
    }),
];

/// What's said of a text in quotes that stands in place of what a setting takes, with its row's `env`.
pub(super) const TEXT_INSTEAD: &[(super::Takes, Option<&str>, Says)] = &[
    (Key, Some("@masked string"), |_| G003::Secret {}.into()),
    (Key, Some("public string"), |name| {
        G003::PublicKey { name }.into()
    }),
    (Image, None, |name| G003::Picture { name }.into()),
];

/// What's said of a variable that isn't `public`, by the setting that needs it to be.
pub(super) const NOT_PUBLIC: &[(&str, Says)] = &[
    ("publicUrl", |variable| {
        G006::PublicWhileBuilding { variable }.into()
    }),
    ("publicKey", |variable| G006::Public { variable }.into()),
];

/// A text of `runtimeText` that depends on its number.
pub(super) const PLURAL: &[&str] = &["plural(…)"];

/// The example of every part of a `plural(…)`.
const A_PLURAL: &str = "runtimeText { tooShort: plural(min, one: \"Use at least @{min} letter.\", other: \"Use at least @{min} letters.\") }";

/// How a destination is sent its key.
pub(super) const CREDENTIALS: &[&str] = &["Bearer(…)", "Basic(…)", "Header(…)", "Query(…)"];
