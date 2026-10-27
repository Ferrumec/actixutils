# actixutils

Reusable middleware, extractors and building blocks for [Actix Web](https://actix.rs/) 4 services.

`actixutils` collects the cross-cutting pieces most HTTP APIs end up writing by hand: JWT authentication,
cookie sessions, rate limiting, idempotent writes, request coalescing, pagination, request IDs, timeouts,
trusted-proxy client-IP resolution, bitmask permission checks and timing-attack mitigation. Each piece is
independent. Use one middleware on one scope, or stack several; there is no framework to adopt.

> **Status:** pre-1.0 (`0.8.x`). The API is still changing, and ideas and contributions are welcome.

## Contents

- [Installation](#installation)
- [Quick start](#quick-start)
- [What's included](#whats-included)
- [Stores: bring your own backend](#stores-bring-your-own-backend)
- [Feature flags](#feature-flags)
- [Crate layout](#crate-layout)
- [Things to know before production](#things-to-know-before-production)
- [Documentation](#documentation)
- [License](#license)

## Installation

```toml
[dependencies]
actixutils = { version = "0.8", features = ["jwt"] }
actix-web = "4"

# Only needed if you use sessions, rate limiting or ReadContext: their
# store / event-stream traits come from `ferrumec`.
ferrumec = "0.5"
```

The crate uses the Rust 2024 edition, so you need Rust 1.85 or newer.

## Quick start

Protect a route with a JWT. Requires the `jwt` feature.

```rust,no_run
use actix_web::{web, App, HttpResponse, HttpServer};
use actixutils::{HS256Signer, Identity, Jwt, Validate};
use std::sync::Arc;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // One signer both issues and validates tokens (HS256). The audience
    // passed here must match the `aud` claim of every token.
    let signer = Arc::new(HS256Signer::new("my-app".into(), "super-secret-key".into()));

    HttpServer::new(move || {
        App::new()
            // The `Jwt<T>` extractor looks for exactly `Arc<dyn Validate<T>>` in app data.
            .app_data(signer.clone() as Arc<dyn Validate<Identity>>)
            .route("/protected", web::get().to(protected))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}

async fn protected(auth: Jwt<Identity>) -> HttpResponse {
    HttpResponse::Ok().json(&auth.0)
}
```

Clients send `Authorization: Bearer <token>` or an `access_token` cookie. A missing or invalid token
produces `401 Unauthorized`.

Issuing a token uses the `Sign` trait on the same signer:

```rust,ignore
use actixutils::{Identity, Sign};

let claims = Identity::new(user_uuid, vec!["my-app".into()]); // valid for 500 seconds
let token = signer.sign(&claims)?;
```

## What's included

### Middleware (`actixutils::middleware`)

| Middleware | What it does |
|---|---|
| `Auth<T>` | Validates a bearer JWT once per request and stores the claims in request extensions |
| `identity`, `authority(bit)` | `from_fn`-style guards: require a valid `Identity`, or an `Authority` with a given permission bit *(feature `jwt`)* |
| `SessionMiddleware<T>` | Cookie-based server-side sessions with dirty tracking; creates a fresh session when none exists (or rejects with `.required()`) |
| `RequiredSession<T>` | Session middleware that always rejects requests without a valid, stored session (`401`) |
| `RateLimiter<T>` | Sliding-window rate limiting per identity (user ID, client IP, ...), `429` when exceeded |
| `Idempotency<S>` | Replays the stored response for a repeated `Idempotency-Key` instead of re-running the handler |
| `Singleflight<K, F>` | Collapses concurrent identical requests into one execution shared by all callers |
| `TimeoutMiddleware` | Returns `504 Gateway Timeout` when a request exceeds a fixed duration |
| `ResponseEqualizer` | Pads responses to a minimum time (plus optional jitter) to blunt timing side channels |
| `ClientIpMiddleware` | Resolves the real client IP, trusting `X-Forwarded-For` only from configured proxy networks |
| `RequestId` | Generates a UUIDv4 per request, adds `X-Request-Id` to the response |
| `PaginationMiddleware` | Parses `?page=&limit=` into a task-local readable anywhere via `Pagination::get()` |
| `PathParams` | Merges path parameters into the `Filters` map, overlaying the query string |
| `ReadContext<T>` | Builds a per-request event-publishing `Context` (request ID + user ID + event stream) |
| `AttachLocal<T>` | Generic "extract a `T`, then run the request inside `T::scope`" helper |

### Extractors (`actixutils::extractors`)

| Extractor | What it does |
|---|---|
| `Jwt<T>` | Validates a bearer JWT (or reuses claims set by `Auth<T>`) and yields `T` *(feature `jwt`)* |
| `Session<T>` | Read/write handle to the current session; any `write()` marks it for saving |
| `ReadSession<T>` | Owned read-only guard over the current session |
| `ClientIp` | The client IP resolved by `ClientIpMiddleware` |
| `Filters` | Arbitrary `?key=value` query pairs as a `HashMap<String, String>` |

### Framework-agnostic pieces (`actixutils::locals`)

- Claim structs: `Identity` (`sub`, `aud`, `iat`, `exp`) and `Authority` (adds a `u128` role bitmask and a
  recipient UUID, with `Authority::check(bit)`).
- JWT traits and implementations: `Sign<T>`, `Validate<T>`, `HS256Signer`, and the split
  `RS256Signer` / `RS256Validator` pair for services that issue tokens and services that only verify them
  *(feature `jwt`)*.
- Store and state types: `IdempotencyStore`, `ProxyConfig`, `Pagination`, `Provider<T>`.

There is also `pubkey::configure`, which serves a PEM public key at `GET /.well-known/public-key.pem`.

## Stores: bring your own backend

The crate ships no storage backends. You provide them, so the same middleware works with a `HashMap` in
tests and Redis or a database in production.

| Used by | Trait you implement |
|---|---|
| `SessionMiddleware`, `RequiredSession` | `ferrumec::Store<Uuid, T>` |
| `RateLimiter<T>` | `ferrumec::Store<T::Id, VecDeque<Instant>>` |
| `Idempotency<S>` | `actixutils::locals::IdempotencyStore` (`acquire` / `get` / `complete` / `release`) |

`ferrumec::Store<K, V>` is an `#[async_trait]` with `get`, `set`, `delete` and `clear`, all returning
`Result<_, Box<dyn Error>>`. `src/middleware/test_session.rs` contains a small in-memory implementation to
copy from.

## Feature flags

| Flag | Default | Enables |
|---|---|---|
| `jwt` | off | `Jwt<T>`, `HS256Signer`, `RS256Signer`, `RS256Validator`, and the `identity` / `authority` guards (pulls in `jsonwebtoken`) |

Everything else, including `Auth<T>`, sessions, rate limiting and `ReadContext`, is always available.
`Auth<T>` only needs some `Validate<T>` implementation, so without `jwt` you can supply your own.

## Crate layout

| Module | Contents |
|---|---|
| `extractors` | Types implementing `FromRequest` |
| `middleware` | Types implementing `Transform`, plus `Pagination`, `Context` and `GetId` re-exports |
| `locals` | Everything that doesn't depend on Actix: claims, signing traits, store traits, task-local state |
| `pubkey` | Public-key endpoint |

Commonly used items are also re-exported at the crate root (`actixutils::Jwt`, `Identity`, `Authority`,
`Session`, `ReadSession`, `Filters`, `Sign`, `Validate`, the signers, ...). `ClientIp` and the
middleware types are reached through their modules.

## Things to know before production

- **Middleware order matters.** The last `.wrap()` call runs first. `RequestId` should be outermost;
  `ReadContext` needs both `RequestId` and an auth middleware to have run; `RateLimiter<ClientIp>` needs
  `ClientIpMiddleware`. See the [middleware guide](docs/middleware/index.md#ordering-matters).
- **`RateLimiter` skips requests it cannot identify.** If the key extractor fails (for example no valid
  token), the request passes through unlimited. Pair it with auth or `ClientIpMiddleware`.
- **Idempotency keys are global per store**, not scoped to a user or route, and every response (including
  errors) is cached for the TTL. Use unguessable client-generated keys.
- **`PaginationMiddleware` does not cap `limit`.** Clamp it where you build your query.
- **Session cookies** are issued with `Path=/` and `HttpOnly` only. There is no `Secure` or `SameSite`
  attribute, so terminate TLS in front and consider adding them at your proxy.
- **Tokens live 500 seconds.** `Identity::new` and `Authority::new` hard-code that expiry.
- **`pubkey::configure` panics at startup** if the `validate.key` environment variable is unset. The name
  contains a dot, so many shells cannot `export` it; set it with `env 'validate.key=...' ./your-binary` or
  your process manager.
- **Argument order differs** between `HS256Signer::new(aud, secret)` and
  `RS256Signer::new(private_key, aud)` / `RS256Validator::new(public_key, aud)`.

## Documentation

- API reference: `cargo doc --open --all-features`
- [Overview and design notes](docs/index.md)
- [Middleware overview, ordering and catalog](docs/middleware/index.md)
- [Tutorial: assembling a service step by step](docs/middleware/TUTORIALS.md)
- [Copy-pasteable examples for every middleware](docs/middleware/EXAMPLES.md)

Run the tests, including the doctests that need JWT support, with `cargo test --all-features`.

## License

MIT. See `Cargo.toml`.
