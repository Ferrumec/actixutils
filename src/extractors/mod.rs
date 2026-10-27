//! Actix-web request extractors (types implementing [`FromRequest`](actix_web::FromRequest)).
//!
//! | Extractor | What it does |
//! |---|---|
//! | [`Jwt<T>`] *(feature `jwt`)* | Validates a Bearer JWT (or reuses claims already set by [`middleware::Auth`](crate::middleware::Auth)) and yields `T` |
//! | [`Session<T>`] | Read/write handle to the current request's session; `write()` marks it for saving |
//! | [`ReadSession<T>`] | Owned read-only guard over the current session, dereferencing to `T` |
//! | [`ClientIp`] | The client IP resolved by [`ClientIpMiddleware`](crate::middleware::ClientIpMiddleware) |
//! | [`Filters`] | Collects arbitrary `?field=value` query-string pairs into a `HashMap` |
//!
//! [`Session<T>`] and [`ReadSession<T>`] only work once a session middleware
//! ([`SessionMiddleware`](crate::middleware::SessionMiddleware) or
//! [`RequiredSession`](crate::middleware::RequiredSession)) has populated the request; without one they
//! fail with `500 Internal Server Error`. [`ClientIp`] likewise needs
//! `ClientIpMiddleware`.
#[cfg(feature = "jwt")]
mod auth;
mod client_ip;
mod filters;
mod read_session;
mod session;
#[cfg(feature = "jwt")]
pub use auth::Jwt;
pub use client_ip::ClientIp;
pub use filters::Filters;
pub use read_session::ReadSession;
pub use session::Session;
