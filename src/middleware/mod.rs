//! Actix-web middleware components.
//!
//! All middleware in this module follows the standard Actix pattern: a lightweight
//! configuration struct (e.g. [`RateLimiter`]) implements
//! [`Transform`](actix_web::dev::Transform), producing a per-worker service wrapper
//! that does the actual work. Where a middleware has a framework-agnostic
//! counterpart (a store trait, a task-local snapshot, a plain data struct), that
//! piece lives in [`crate::locals`]; some of it ([`Pagination`], [`Context`], [`GetId`])
//! is re-exported here for convenience.
//!
//! | Middleware | What it does |
//! |---|---|
//! | [`Auth<T>`] | Validates a Bearer JWT (header or `access_token` cookie) and stores claims in request extensions |
//! | [`SessionMiddleware<T>`] | Cookie-based, server-side sessions; creates a session when none exists (or `401` via [`required`](SessionMiddleware::required)) |
//! | [`RequiredSession<T>`] | Cookie-based sessions that must already exist, otherwise `401` |
//! | [`RateLimiter<T>`] | Sliding-window per-identity rate limiting (key trait: [`locals::rate_limiter::GetId`](crate::locals::rate_limiter::GetId); store: [`ferrumec::Store`]) |
//! | [`Idempotency<S>`] | Caches responses by idempotency key to prevent duplicate mutations (store trait: [`locals::IdempotencyStore`](crate::locals::IdempotencyStore)) |
//! | [`Singleflight<K, F>`] | Request coalescing: concurrent requests with the same key share one execution |
//! | [`TimeoutMiddleware`] | Aborts a request with `504 Gateway Timeout` if it exceeds a fixed duration |
//! | [`ResponseEqualizer`] | Pads responses to a minimum duration, mitigating timing attacks |
//! | [`ClientIpMiddleware`] | Resolves the client IP, trusting `X-Forwarded-For` only from configured proxies; read it with the [`ClientIp`](crate::extractors::ClientIp) extractor |
//! | [`RequestId`] / [`RequestIdStr`] | Generates a UUID per request and adds `X-Request-Id` to responses |
//! | [`PaginationMiddleware`] | Parses `?page=&limit=` and stores params in a task-local (state: [`locals::pagination`](crate::locals::pagination)) |
//! | [`PathParams`] | Merges matched path parameters into [`Filters`](crate::extractors::Filters), overlaying them on the query string |
//! | [`Context`] / [`ReadContext<T>`] | Builds a typed-eventbus publishing context per request |
//! | [`AttachLocal<T>`] / [`SetLocal`] | Generic helper that extracts a `T` up front and runs the rest of the request inside `T::scope` (e.g. to populate a task-local) |
//!
//! The [`Session<T>`](crate::extractors::Session) and
//! [`ReadSession<T>`](crate::extractors::ReadSession) extractors that read what the session
//! middleware loads live in [`crate::extractors`].
//!
//! ## Ordering
//!
//! The *last* `.wrap()` call is the outermost layer and runs first. [`RequestId`] should
//! generally be outermost; [`ClientIpMiddleware`] must run before anything keyed on
//! [`ClientIp`](crate::extractors::ClientIp); an auth middleware must run before
//! [`ReadContext`] or a rate limiter keyed on the authenticated user.
//!
//! ## Helper functions *(feature `jwt`)*
//!
//! [`identity`] and [`authority`] are `Next`-style middleware functions (for use with
//! [`from_fn`](actix_web::middleware::from_fn)) that require a valid
//! [`Identity`](crate::locals::Identity) token, or an
//! [`Authority`](crate::locals::Authority) token with a given permission bit set, respectively.

mod attach_local;
mod auth;
mod client_ip;
mod coalesce;
mod constant_time;

mod context;
#[cfg(feature = "jwt")]
mod fns;
mod idempotency;
mod pagination;
mod path_params;
mod rate_limiter;
mod request_id;
mod required_session;
mod session;
mod test_coalesce;
#[cfg(test)]
mod test_session;
mod timeout;
pub use attach_local::{AttachLocal, SetLocal};
pub use auth::Auth;
pub use client_ip::ClientIpMiddleware;
pub use coalesce::Singleflight;
pub use constant_time::ResponseEqualizer;

pub use context::{Context, GetId, ReadContext};
#[cfg(feature = "jwt")]
pub use fns::{authority, identity};
pub use idempotency::Idempotency;
pub use pagination::{Pagination, PaginationMiddleware};
pub use path_params::PathParams;
pub use rate_limiter::RateLimiter;
pub use request_id::{RequestId, RequestIdStr};
pub use required_session::RequiredSession;
pub use session::SessionMiddleware;
pub use timeout::TimeoutMiddleware;
