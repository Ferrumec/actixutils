use crate::locals::rate_limiter::GetId;
use actix_web::{Error, FromRequest, HttpMessage, HttpRequest};
use futures_util::future::{Ready, ready};
use std::net::IpAddr;

/// The resolved IP address of the client that sent the request.
///
/// Inserted into the request extensions by
/// [`ClientIpMiddleware`](crate::middleware::ClientIpMiddleware), which honours
/// `X-Forwarded-For` only when the direct peer is a trusted proxy. Use it as a handler
/// argument, or as a [`RateLimiter`](crate::middleware::RateLimiter) key: it implements
/// [`GetId`] with `Id = IpAddr`.
///
/// # Errors
/// Extraction fails with `500 Internal Server Error` if `ClientIpMiddleware` did not run for
/// the request, or the connection had no peer address.
///
/// # Example
/// ```rust,no_run
/// use actixutils::extractors::ClientIp;
/// use actix_web::HttpResponse;
///
/// async fn whoami(ip: ClientIp) -> HttpResponse {
///     HttpResponse::Ok().body(ip.ip().to_string())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ClientIp(pub IpAddr);

impl ClientIp {
    /// Returns the client's IP address.
    pub fn ip(&self) -> IpAddr {
        self.0
    }
}

impl GetId for ClientIp {
    type Id = IpAddr;
    fn id(&self) -> Self::Id {
        self.0
    }
}

impl FromRequest for ClientIp {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut actix_web::dev::Payload) -> Self::Future {
        ready(req.extensions().get::<ClientIp>().copied().ok_or_else(|| {
            actix_web::error::ErrorInternalServerError("client IP middleware is not configured")
        }))
    }
}
