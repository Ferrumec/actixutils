use crate::extractors::Session;
use actix_web::{Error, FromRequest, HttpMessage, HttpRequest, dev::Payload, error};
use futures_util::future::LocalBoxFuture;
use tokio::sync::OwnedRwLockReadGuard;

/// A read-only, owned view of the current request's session, dereferencing to `T`.
///
/// Unlike [`Session::read`], this holds an *owned* read guard, so it can be taken as a
/// handler argument and used without an `.await`. It never marks the session dirty, so a
/// handler that only takes `ReadSession<T>` causes no store write.
///
/// Requires [`SessionMiddleware`](crate::middleware::SessionMiddleware) or
/// [`RequiredSession`](crate::middleware::RequiredSession) to have run, otherwise extraction
/// fails with `500 Internal Server Error`.
///
/// Don't call [`Session::write`] in the same handler while this guard is alive: the write
/// waits for the read lock, which is never released.
///
/// # Example
/// ```rust,ignore
/// use actixutils::ReadSession;
///
/// async fn cart_size(cart: ReadSession<CartSession>) -> HttpResponse {
///     HttpResponse::Ok().body(cart.item_ids.len().to_string())
/// }
/// ```
pub struct ReadSession<T>(pub OwnedRwLockReadGuard<T>);

impl<T: 'static> FromRequest for ReadSession<T> {
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        // clone the Arc out now, while we still have the borrow
        let session = req.extensions().get::<Session<T>>().cloned();

        Box::pin(async move {
            match session {
                Some(session) => Ok(ReadSession(session.data.read_owned().await)),
                None => {
                    tracing::error!(
                        "No session in request. Did you forget to wrap SessionMiddleware?"
                    );
                    Err(error::ErrorInternalServerError(
                        "Session requested without SessionMiddleware",
                    ))
                }
            }
        })
    }
}

use std::ops::Deref;

impl<T> Deref for ReadSession<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
