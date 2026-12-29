//! Settings that are right by themselves and don't work beside each other, or that need another one (API reference →
//! 17. Configuration, setting by setting; 15.2 Offline start). Beside each stands what the error says to write, and
//! the correct code that looks most like the mistake.

use super::assert_files;

/// "`fallback`: Required when `enabled` is `true`" (15.2).
#[test]
fn an_offline_start_needs_the_page_that_is_shown_without_a_connection() {
    assert_files(
        r##"
== on, and no page
config {
  «offline» { enabled: true }
}
! G009.no-fallback

== a slip in its name, which is the one mistake
config {
  offline { enabled: true, «falback»: "/offline" }
}
! G001.near  block: offline, name: falback, near: fallback [writes fallback]

== on, with the page
config {
  offline { enabled: true, fallback: "/offline" }
}

== off
config {
  offline { enabled: false }
}

== a page, and off as long as nothing says otherwise
config {
  offline { fallback: "/offline" }
}
"##,
    );
}

/// "On `Static`, which has no server, writing it is an error": for `storage`, `coordination` and `serverFiles` (17.3
/// and 17.5), and for `redirects` (17.4).
#[test]
fn what_only_a_server_reads_does_not_go_with_a_target_that_has_none() {
    assert_files(
        r##"
== all four
config {
  target: Static
  «storage»: Redis(env.cacheRedisUrl)
  «coordination»: Redis(env.coordinationRedisUrl)
  «serverFiles»: ["drizzle"]
  «redirects» { "/old": "/new" }
  env { @masked string cacheRedisUrl; @masked string coordinationRedisUrl }
}
! G009.no-server  name: storage
! G009.no-server  name: coordination
! G009.no-server  name: serverFiles
! G009.no-server  name: redirects

== above the target, and as it is when nothing is written
config {
  «storage»: Memory
  target: Static
}
! G009.no-server  name: storage

== what works without a server
config {
  target: Static
  publicUrl: "https://journal.example"
  navigation { keptPages: 5 }
  offline { enabled: true, fallback: "/offline" }
}

== all four with a server
config {
  target: Node(port: 3000)
  storage: Redis(env.cacheRedisUrl)
  coordination: Redis(env.coordinationRedisUrl)
  serverFiles: ["drizzle"]
  redirects { "/old": "/new" }
  env { @masked string cacheRedisUrl; @masked string coordinationRedisUrl }
}

== all four with no target, which is a server too
config {
  storage: Memory
  coordination: Memory
  serverFiles: ["drizzle"]
  redirects { "/old": "/new" }
}
"##,
    );
}

/// "Not with `packages`: a package sends its own key, so pass the key to the package's client" (17.3, `Destination`).
#[test]
fn a_destination_adds_a_key_to_your_own_calls_and_not_to_those_of_a_package() {
    assert_files(
        r##"
== both
config {
  destinations {
    stripe: Destination { url: "https://api.stripe.com", «credentials»: Bearer(env.stripeKey), packages: ["stripe"] }
  }
  env { @masked string stripeKey }
}
! G009.key-and-packages

== each in a destination of its own
config {
  destinations {
    stripe: Destination { url: "https://api.stripe.com", packages: ["stripe"] }
    rates: Destination { url: "https://api.rates.example", credentials: Bearer(env.ratesKey) }
  }
  env { @masked string ratesKey }
}

== two for one address, "unless one names packages and the other doesn't"
config {
  destinations {
    photos: Destination { url: "https://photos.example", credentials: Header(name: "X-Api-Key", value: env.storageKey) }
    s3: Destination { url: "https://photos.example", packages: ["@aws-sdk/client-s3"] }
  }
  env { @masked string storageKey }
}
"##,
    );
}

/// "The two stores never share a Redis server … The same expression for both settings is a compile error; two addresses
/// that reach one Redis server are a `Warn` as the server starts" (17.3).
#[test]
fn the_cache_and_the_store_that_must_not_drop_anything_have_a_redis_each() {
    assert_files(
        r##"
== one variable
config {
  storage: Redis(env.redisUrl)
  «coordination»: Redis(env.redisUrl)
  env { @masked string redisUrl }
}
! G009.one-redis

== one address
config {
  storage: Redis("redis://localhost:6379")
  «coordination»: Redis("redis://localhost:6379")
}
! G009.one-redis

== one with the name of the argument, and one without
config {
  storage: Redis(env.redisUrl)
  «coordination»: Redis(url: env.redisUrl)
  env { @masked string redisUrl }
}
! G009.one-redis

== a variable each
config {
  storage: Redis(env.cacheRedisUrl)
  coordination: Redis(env.coordinationRedisUrl)
  env { @masked string cacheRedisUrl; @masked string coordinationRedisUrl }
}

== an address each, of which only a server can say that they lead to one Redis
config {
  storage: Redis("redis://localhost:6379/0")
  coordination: Redis("redis://localhost:6379/1")
}

== one of them in memory
config {
  storage: Memory
  coordination: Redis(env.redisUrl)
  env { @masked string redisUrl }
}

== both in memory
config {
  storage: Memory(limit: 128MB)
  coordination: Memory
}
"##,
    );
}
