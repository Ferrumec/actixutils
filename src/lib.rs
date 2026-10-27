//! # actixutils
//!
//! Reusable middleware, extractors, and building blocks for
//! [Actix Web](https://actix.rs/) 4 applications.
//!
//! Actixutils collects the cross-cutting pieces most HTTP services end up writing by hand.
//! Each piece is independent: use one middleware on one scope, or stack several.
//!
//! - **JWT authentication**: HS256 (HMAC) and RS256 (RSA) signing and validation
//!   *(feature `jwt`)*
//! - **Request extractors**: [`Jwt<T>`](extractors::Jwt) for JWT-authenticated handler
//!   arguments, [`Session<T>`](extractors::Session) / [`ReadSession<T>`](extractors::ReadSession)
//!   for cookie sessions, [`ClientIp`](extractors::ClientIp), and
//!   [`Filters`](extractors::Filters) for ad-hoc query-string filters
//! - **Middleware suite**: authentication, sessions, rate limiting, idempotency, request
//!   coalescing, timeouts, pagination, request IDs, trusted-proxy client-IP resolution,
//!   constant-time response equalisation, and event-publishing context propagation
//! - **Role-based authorisation**: bitmask permission checks via [`Authority`]
//!
//! ## Quick start
//!
//! Requires the `jwt` feature.
//!
//! ```rust,no_run
//! use actixutils::{HS256Signer, Identity, Jwt, Validate};
//! use actix_web::{web, App, HttpServer, HttpResponse};
//! use std::sync::Arc;
//!
//! #[actix_web::main]
//! async fn main() -> std::io::Result<()> {
//!     let signer = Arc::new(HS256Signer::new(
//!         "my-app".to_string(),
//!         "super-secret-key".to_string(),
//!     ));
//!
//!     HttpServer::new(move || {
//!         App::new()
//!             // The extractor looks for exactly `Arc<dyn Validate<T>>` in app data.
//!             // `web::Data::from(...)` would store a different type and not be found.
//!             .app_data(signer.clone() as Arc<dyn Validate<Identity>>)
//!             .route("/protected", web::get().to(protected))
//!     })
//!     .bind("127.0.0.1:8080")?
//!     .run()
//!     .await
//! }
//!
//! async fn protected(auth: Jwt<Identity>) -> HttpResponse {
//!     HttpResponse::Ok().json(&auth.0)
//! }
//! ```
//!
//! ## Crate layout
//!
//! The crate is organised into three top-level modules, split by whether an item
//! depends on `actix-web`, plus a small standalone module:
//!
//! | Module | Contains |
//! |---|---|
//! | [`extractors`] | Types implementing [`FromRequest`](actix_web::FromRequest): [`Jwt<T>`](extractors::Jwt), [`Session<T>`](extractors::Session), [`ReadSession<T>`](extractors::ReadSession), [`ClientIp`](extractors::ClientIp), [`Filters`](extractors::Filters) |
//! | [`middleware`] | Types implementing [`Transform`](actix_web::dev::Transform): the full middleware suite, including [`SessionMiddleware`](middleware::SessionMiddleware) |
//! | [`locals`] | Framework-agnostic items: claim structs, signing traits, [`IdempotencyStore`](locals::IdempotencyStore), [`ProxyConfig`](locals::ProxyConfig), and task-local state |
//! | [`pubkey`] | A route that serves an RSA public key at `/.well-known/public-key.pem` |
//!
//! ## Crate-root re-exports
//!
//! | Export | What it provides |
//! |---|---|
//! | [`Jwt<T>`] *(feature `jwt`)* | Extractor that validates a Bearer token (header or `access_token` cookie) and yields `T` |
//! | [`Identity`] / [`Authority`] | Standard JWT claim structs |
//! | [`HS256Signer`] *(feature `jwt`)* | HMAC-SHA-256 signer + validator |
//! | [`RS256Signer`] / [`RS256Validator`] *(feature `jwt`)* | RSA-SHA-256 signer / validator |
//! | [`Sign<T>`] / [`Validate<T>`] | Core signing / validation traits |
//! | [`Session<T>`] / [`ReadSession<T>`] | Session extractors (populated by [`middleware::SessionMiddleware`] or [`middleware::RequiredSession`]) |
//! | [`Filters`] | Query-string filter extractor |
//! | [`Provider<T>`] | Lightweight dependency-injection trait |
//!
//! [`ClientIp`](extractors::ClientIp) and all middleware types are reached through their modules.
//!
//! ## Stores
//!
//! The crate ships no storage backends. Sessions and rate limiting use the
//! [`ferrumec::Store`] trait (`get`/`set`/`delete`/`clear`); idempotency uses
//! [`locals::IdempotencyStore`]. Implement them over a `HashMap`, Redis, or a database.
//!
//! ## Feature flags
//!
//! | Flag | Enables |
//! |---|---|
//! | `jwt` | [`Jwt<T>`](extractors::Jwt), [`HS256Signer`], [`RS256Signer`], [`RS256Validator`], and the [`middleware::identity`] / [`middleware::authority`] guards |
//!
//! Everything else, including [`middleware::Auth`], is always available. Rustdoc examples that
//! use JWT types need the flag, so run tests with `cargo test --all-features`.

#[macro_export]
macro_rules! filters {
    // filters!(name, age)
    ( $( $k:ident ),* $(,)? ) => {
        &actixutils::Filters::from(
            ::std::collections::HashMap::from([
                $( (stringify!($k), $k) ),*
            ])
        )
    };
    // filters!("name" => name)
    ( $( $k:expr => $v:expr ),* $(,)? ) => {
        &actixutils::Filters::from(::std::collections::HashMap::from([$( ($k, $v) ),*]))
    };
    
}

pub mod extractors;
pub mod locals;
pub mod middleware;
pub mod pubkey;

#[cfg(feature = "jwt")]
pub use extractors::Jwt;
pub use extractors::{Filters, ReadSession, Session};
pub use locals::{Authority, Identity, Provider, Sign, Validate};
#[cfg(feature = "jwt")]
pub use locals::{HS256Signer, RS256Signer, RS256Validator};
