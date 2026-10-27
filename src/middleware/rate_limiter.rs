//! Sliding-window, per-identity rate limiting middleware.
//!
//! [`RateLimiter<T>`] tracks the number of requests made by each identity within a
//! rolling time window. Identities are extracted from the request using Actix-web's
//! [`FromRequest`] mechanism — any extractor that implements
//! [`GetId`](crate::locals::rate_limiter::GetId) can be used as the key (e.g.
//! [`Jwt<Identity>`](crate::extractors::Jwt), a session type, or a custom IP
//! extractor).
//!
//! When the limit is exceeded the middleware returns `429 Too Many Requests`
//! immediately, without invoking downstream handlers.
//!
//! If the identity extractor *fails* (for example no valid token, or
//! [`ClientIp`](crate::extractors::ClientIp) without its middleware), the request is
//! **not** rejected: it passes through unlimited. Pair the limiter with something that
//! rejects unidentified requests if you need that. Reads and writes to the store are
//! two separate steps, so concurrent requests from one identity can slightly overshoot
//! the limit.
//!
//! Timestamp tracking is delegated to a pluggable [`Store`], keyed by
//! `T::Id` and storing a `VecDeque<Instant>` of recent request times per
//! identity; old timestamps are pruned lazily on each request. An in-memory
//! `Store` is suitable for single-instance deployments; for multi-node rate
//! limiting, back the store with Redis or a similar shared backend.
//!
//! # Example
//! ```ignore
//! use actixutils::extractors::Jwt as Auth;
//! use actixutils::locals::Identity;
//! use actixutils::middleware::RateLimiter;
//! use actix_web::{web, App};
//! use std::sync::Arc;
//! use std::time::Duration;
//! use uuid::Uuid;
//!
//! // Implement GetId for the extractor type you want to key on
//! // (In your own crate, wrap the extractor in a local type: the orphan rule forbids
//! // implementing this trait for `Auth<Identity>` outside actixutils.)
//! impl actixutils::locals::rate_limiter::GetId for Auth<Identity> {
//!     type Id = Uuid;
//!     fn id(&self) -> Uuid { self.0.sub }
//! }
//!
//! let store = Arc::new(my_store()); // any impl of `ferrumec::Store<Uuid, VecDeque<Instant>>`
//!
//! App::new().service(
//!     web::scope("/api")
//!         .wrap(RateLimiter::<Auth<Identity>>::new(store, 100, Duration::from_secs(60)))
//! );
//! ```

use crate::locals::rate_limiter::GetId;
use actix_web::{
    Error, FromRequest, HttpResponse,
    body::EitherBody,
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
};
use ferrumec::Store;
use std::{
    collections::VecDeque,
    future::{Ready, ready},
    marker::PhantomData,
    sync::Arc,
    task::{Context, Poll},
    time::{Duration, Instant},
};

use futures_util::future::LocalBoxFuture;

/// Middleware factory for sliding-window rate limiting.
///
/// `T` must implement both [`FromRequest`] (so it can be extracted per request)
/// and [`GetId`] (so a unique key can be derived).
///
/// Construct with [`RateLimiter::new`], supplying a [`Store`] to persist
/// per-identity request timestamps in.
pub struct RateLimiter<T>
where
    T: GetId,
{
    max_requests: usize,
    window: Duration,
    store: Arc<dyn Store<T::Id, VecDeque<Instant>>>,
    _marker: PhantomData<T>,
}

impl<T> Clone for RateLimiter<T>
where
    T: GetId,
{
    fn clone(&self) -> Self {
        Self {
            max_requests: self.max_requests,
            window: self.window,
            store: Arc::clone(&self.store),
            _marker: PhantomData,
        }
    }
}

impl<T> RateLimiter<T>
where
    T: GetId,
{
    /// Create a new `RateLimiter`.
    ///
    /// # Arguments
    /// * `store`        — Backing store for per-identity request timestamps.
    /// * `max_requests` — Maximum requests allowed per identity within `window`.
    /// * `window`       — Duration of the sliding time window.
    pub fn new(
        store: Arc<dyn Store<T::Id, VecDeque<Instant>>>,
        max_requests: usize,
        window: Duration,
    ) -> Self {
        Self {
            max_requests,
            window,
            store,
            _marker: PhantomData,
        }
    }
}

impl<S, B, T> Transform<S, ServiceRequest> for RateLimiter<T>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
    T: FromRequest + GetId + 'static,
    T::Future: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = RateLimiterMiddleware<S, T>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RateLimiterMiddleware {
            service: Arc::new(service),
            limiter: self.clone(),
            _marker: PhantomData,
        }))
    }
}

/// The inner service produced by [`RateLimiter`].
pub struct RateLimiterMiddleware<S, T>
where
    T: GetId,
{
    service: Arc<S>,
    limiter: RateLimiter<T>,
    _marker: PhantomData<T>,
}

impl<S, B, T> Service<ServiceRequest> for RateLimiterMiddleware<S, T>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
    T: FromRequest + GetId + 'static,
    T::Future: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Error>>;

    fn poll_ready(&self, ctx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, mut req: ServiceRequest) -> Self::Future {
        let limiter = self.limiter.clone();
        let service = Arc::clone(&self.service);

        Box::pin(async move {
            let (http_req, payload) = req.parts_mut();

            if let Ok(identity) = T::from_request(http_req, payload).await {
                let id = identity.id();
                let now = Instant::now();

                let mut entry = limiter.store.get(&id).await?.unwrap_or_default();

                // Purge timestamps outside the current window
                while let Some(timestamp) = entry.front() {
                    if now.duration_since(*timestamp) > limiter.window {
                        entry.pop_front();
                    } else {
                        break;
                    }
                }

                if entry.len() >= limiter.max_requests {
                    drop(entry);
                    let response = req.into_response(
                        HttpResponse::TooManyRequests()
                            .body("Rate limit exceeded")
                            .map_into_right_body(),
                    );
                    return Ok(response);
                }

                entry.push_back(now);
                limiter.store.set(&id, entry).await?;
            }

            let res = service.call(req).await?;
            Ok(res.map_into_left_body())
        })
    }
}
