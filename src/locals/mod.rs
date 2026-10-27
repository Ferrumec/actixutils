//! Framework-agnostic types, traits, and task-local state.
//!
//! Nothing in this module (or its descendants) depends on `actix-web` directly.
//! These are the building blocks — JWT claim structs, signing/validation traits
//! and their HS256/RS256 implementations, store traits, task-local pagination
//! state, and the event-publishing [`Context`] — that the Actix-web-specific
//! [`crate::extractors`] and [`crate::middleware`] wire into a request pipeline.
//!
//! | Item | What it provides |
//! |---|---|
//! | [`Identity`] / [`Authority`] | Standard JWT claim structs |
//! | [`Sign<T>`] / [`Validate<T>`] | Core signing / validation traits |
//! | [`HS256Signer`] *(feature `jwt`)* | HMAC-SHA-256 signer + validator |
//! | [`RS256Signer`] / [`RS256Validator`] *(feature `jwt`)* | RSA-SHA-256 signer / validator |
//! | [`Provider<T>`] | Lightweight dependency-injection trait |
//! | [`IdempotencyStore`] | Backing store trait for the idempotency middleware (with [`CachedResponse`] and [`IdempotencyState`]) |
//! | [`ProxyConfig`] | Trusted proxy networks used by [`ClientIpMiddleware`](crate::middleware::ClientIpMiddleware) |
//! | [`pagination::Pagination`] | Task-local pagination snapshot |
//! | [`rate_limiter::GetId`] | Identity-key trait for [`RateLimiter`](crate::middleware::RateLimiter) |
//! | [`context::Context`] / [`GetId`] | Task-scoped event-publishing context, and the trait that finds the acting user's UUID |
//!
//! Note there are two traits named `GetId`: [`GetId`] (this module's root, `get_id() -> Uuid`)
//! is used by [`ReadContext`](crate::middleware::ReadContext), while [`rate_limiter::GetId`]
//! (associated `Id` type, `id()`) is used by `RateLimiter`.

mod claims;
#[cfg(feature = "jwt")]
mod hs256;
mod idempotency;
pub mod pagination;
mod provider;
mod proxy_cfg;
pub mod rate_limiter;
#[cfg(feature = "jwt")]
mod rs256;
mod signer_core;
pub use proxy_cfg::ProxyConfig;

pub mod context;
pub use claims::{Authority, Identity};
#[cfg(feature = "jwt")]
pub use hs256::HS256Signer;
pub use idempotency::{CachedResponse, IdempotencyState, IdempotencyStore};
pub use pagination::Pagination;
pub use provider::Provider;
#[cfg(feature = "jwt")]
pub use rs256::{RS256Signer, RS256Validator};
pub use signer_core::{Sign, Validate};

pub use context::{Context, GetId};
