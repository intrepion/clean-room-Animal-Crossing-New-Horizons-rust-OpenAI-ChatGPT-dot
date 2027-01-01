//! Optional bounded ConnectRPC transport over Axum. Store and authentication remain independent.
use crate::{
    Error,
    auth::{ApiError, LocalApi},
};
use axum::{Router, routing::get};
use connectrpc::{ConnectError, Limits, RequestContext, Response, ServiceRequest, ServiceResult};
use std::sync::{Arc, Mutex};
use tokio::sync::Semaphore;

use crate::proto::driftwillow::island::v1::*;

struct Rpc {
    api: Arc<Mutex<LocalApi>>,
    permits: Arc<Semaphore>,
}
fn authorization(ctx: &RequestContext) -> Option<String> {
    let mut values = ctx.headers().get_all("authorization").iter();
    let value = values.next()?.to_str().ok()?;
    if values.next().is_some() {
        return None;
    }
    Some(value.to_owned())
}
fn mapped(error: ApiError) -> ConnectError {
    match error {
        ApiError::Unauthorized => {
            ConnectError::unauthenticated("Local instance authorization required")
        }
        ApiError::Store(Error::InvalidSlot) => {
            ConnectError::invalid_argument("Invalid island slot")
        }
        ApiError::Store(Error::InvalidSave) => {
            ConnectError::invalid_argument("Invalid portable island snapshot")
        }
        ApiError::Store(Error::InvalidRevision) => {
            ConnectError::invalid_argument("Invalid expected revision")
        }
        ApiError::Store(Error::Conflict) => {
            ConnectError::failed_precondition("Island revision changed; review and retry")
        }
        ApiError::Store(Error::Database(_)) => ConnectError::internal("Island storage unavailable"),
    }
}
fn busy(_: tokio::sync::TryAcquireError) -> ConnectError {
    ConnectError::resource_exhausted("Local island store is busy")
}
fn poisoned(_: std::sync::PoisonError<std::sync::MutexGuard<'_, LocalApi>>) -> ConnectError {
    ConnectError::internal("Island storage unavailable")
}
fn worker_failed(_: tokio::task::JoinError) -> ConnectError {
    ConnectError::internal("Island storage unavailable")
}
impl Rpc {
    async fn blocking<T: Send + 'static>(
        &self,
        op: impl FnOnce(&LocalApi) -> Result<T, ApiError> + Send + 'static,
    ) -> Result<T, ConnectError> {
        let permit = self.permits.clone().try_acquire_owned().map_err(busy)?;
        let api = self.api.clone();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let api = api.lock().map_err(poisoned)?;
            op(&api).map_err(mapped)
        })
        .await
        .map_err(worker_failed)?
    }
}
impl IslandService for Rpc {
    async fn get_island<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, GetIslandRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<GetIslandResponse> + Send + use<'a>> {
        let auth = authorization(&ctx);
        let slot = request.slot.to_owned();
        let value = self
            .blocking(move |api| api.get(auth.as_deref(), &slot))
            .await?;
        Response::ok(match value {
            Some(r) => GetIslandResponse {
                found: true,
                revision: r.number,
                snapshot: r.snapshot,
                ..Default::default()
            },
            None => GetIslandResponse::default(),
        })
    }
    async fn put_island<'a>(
        &'a self,
        ctx: RequestContext,
        request: ServiceRequest<'_, PutIslandRequest>,
    ) -> ServiceResult<impl connectrpc::Encodable<PutIslandResponse> + Send + use<'a>> {
        let auth = authorization(&ctx);
        let slot = request.slot.to_owned();
        let snapshot = request.snapshot.to_owned();
        let expected = request.expected_revision;
        let value = self
            .blocking(move |api| api.put(auth.as_deref(), &slot, expected, &snapshot))
            .await?;
        Response::ok(PutIslandResponse {
            revision: value.number,
            snapshot: value.snapshot,
            ..Default::default()
        })
    }
}
/// Local handler; callers must bind a loopback listener, not expose this as a public service.
pub fn router(api: LocalApi) -> Router {
    let connect = connectrpc::Router::new().add_service(Arc::new(Rpc {
        api: Arc::new(Mutex::new(api)),
        permits: Arc::new(Semaphore::new(8)),
    }));
    let limits = Limits::default()
        .with_max_request_body_size(16 * 1024)
        .with_max_message_size(16 * 1024);
    Router::new()
        .route("/health", get(|| async { "OK" }))
        .fallback_service(connect.into_axum_service().with_limits(limits))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Store, auth::LocalToken};
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use driftwillow_world::World;
    use serde_json::{Value, json};
    use tower::ServiceExt;
    fn fixture() -> (Router, String) {
        // Synthetic test credential only; no production default.
        let token = "ab".repeat(32);
        (
            router(LocalApi::new(
                Store::memory().unwrap(),
                LocalToken::from_hex(&token).unwrap(),
            )),
            format!("Bearer {token}"),
        )
    }
    async fn call(
        app: &Router,
        method: &str,
        headers: &[&str],
        request: Value,
    ) -> (StatusCode, Value) {
        let mut b = Request::builder()
            .method("POST")
            .uri(format!("/driftwillow.island.v1.IslandService/{method}"))
            .header("content-type", "application/json")
            .header("connect-protocol-version", "1");
        for value in headers {
            b = b.header("authorization", *value);
        }
        let response = app
            .clone()
            .oneshot(b.body(Body::from(request.to_string())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 32768).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }
    #[tokio::test]
    async fn real_connect_router_enforces_authorization_revision_and_bounds() {
        let (app, auth) = fixture();
        let snapshot = World::new(42).save_hex();
        let other = World::new(7).save_hex();
        let (status, _) = call(&app, "GetIsland", &[], json!({"slot":"home"})).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let (status, _) = call(&app, "GetIsland", &[&auth, &auth], json!({"slot":"home"})).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let (status, body) = call(&app, "GetIsland", &[&auth], json!({"slot":"home"})).await;
        assert_eq!(status, StatusCode::OK);
        assert_ne!(body.get("found"), Some(&json!(true)));
        let (status, body) = call(
            &app,
            "PutIsland",
            &[&auth],
            json!({"slot":"home","expectedRevision":"0","snapshot":snapshot}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["revision"], "1");
        assert_eq!(body["snapshot"], snapshot);
        let (status, _) = call(
            &app,
            "PutIsland",
            &[],
            json!({"slot":"home","expectedRevision":"1","snapshot":other}),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let (status, body) = call(&app, "GetIsland", &[&auth], json!({"slot":"home"})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["found"], true);
        assert_eq!(body["snapshot"], snapshot);
        let (status, body) = call(
            &app,
            "PutIsland",
            &[&auth],
            json!({"slot":"home","expectedRevision":"0","snapshot":other}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "failed_precondition");
        for bad in [
            json!({"slot":"x/y","expectedRevision":"1","snapshot":snapshot}),
            json!({"slot":"home","expectedRevision":"1","snapshot":"bad"}),
            json!({"slot":"home","expectedRevision":"-1","snapshot":snapshot}),
        ] {
            let (status, body) = call(&app, "PutIsland", &[&auth], bad).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(body["code"], "invalid_argument");
        }
        let (status, body) = call(
            &app,
            "PutIsland",
            &[&auth],
            json!({"slot":"home","expectedRevision":"1","snapshot":other}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["revision"], "2");
        let (status, _) = call(
            &app,
            "PutIsland",
            &[&auth],
            json!({"slot":"home","expectedRevision":"2","snapshot":"x".repeat(20_000)}),
        )
        .await;
        assert_ne!(status, StatusCode::OK);
        let (_, read) = call(&app, "GetIsland", &[&auth], json!({"slot":"home"})).await;
        assert_eq!(read["snapshot"], other);
        assert_eq!(read["revision"], "2");
        let health = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health.status(), StatusCode::OK);
        assert_eq!(
            to_bytes(health.into_body(), 1024).await.unwrap().as_ref(),
            b"OK"
        );
    }
    #[tokio::test]
    async fn generated_binary_messages_roundtrip_through_same_router() {
        use buffa::Message;
        let (app, auth) = fixture();
        let snapshot = World::new(99).save_hex();
        let value = PutIslandRequest {
            slot: "binary".into(),
            expected_revision: 0,
            snapshot: snapshot.clone(),
            ..Default::default()
        };
        let req = Request::builder()
            .method("POST")
            .uri("/driftwillow.island.v1.IslandService/PutIsland")
            .header("content-type", "application/proto")
            .header("connect-protocol-version", "1")
            .header("authorization", &auth)
            .body(Body::from(value.encode_to_vec()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = to_bytes(res.into_body(), 32768).await.unwrap();
        let decoded = PutIslandResponse::decode_from_slice(&bytes).unwrap();
        assert_eq!(decoded.revision, 1);
        assert_eq!(decoded.snapshot, snapshot);
        let (_, json) = call(&app, "GetIsland", &[&auth], json!({"slot":"binary"})).await;
        assert_eq!(json["revision"], "1");
        assert_eq!(json["snapshot"], snapshot);
    }
    fn no_op(_: &LocalApi) -> Result<(), ApiError> {
        Ok(())
    }
    #[tokio::test]
    async fn bounded_blocking_and_internal_errors_are_not_leaked() {
        let token = LocalToken::from_hex(&"ab".repeat(32)).unwrap();
        let state = Arc::new(Mutex::new(LocalApi::new(Store::memory().unwrap(), token)));
        let rpc = Rpc {
            api: state.clone(),
            permits: Arc::new(Semaphore::new(0)),
        };
        let error = rpc.blocking(no_op).await.unwrap_err();
        assert_eq!(error.code, connectrpc::ErrorCode::ResourceExhausted);
        let rpc = Rpc {
            api: state.clone(),
            permits: Arc::new(Semaphore::new(1)),
        };
        rpc.blocking(no_op).await.unwrap();
        let error = rpc
            .blocking::<()>(|_| panic!("synthetic worker panic"))
            .await
            .unwrap_err();
        assert_eq!(error.code, connectrpc::ErrorCode::Internal);
        let error = rpc.blocking(no_op).await.unwrap_err();
        assert_eq!(error.code, connectrpc::ErrorCode::Internal);
        assert_eq!(
            mapped(ApiError::Store(Error::Database(
                rusqlite::Error::InvalidQuery
            )))
            .code,
            connectrpc::ErrorCode::Internal
        );
        let mut headers = axum::http::HeaderMap::new();
        headers.insert(
            "authorization",
            axum::http::HeaderValue::from_bytes(&[0xff]).unwrap(),
        );
        assert_eq!(authorization(&RequestContext::new(headers)), None);
    }
}
