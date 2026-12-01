//! Goldenbee Gateway product application.

use axum::{Json, Router, routing::get};
use common::Health;

/// Build the Gateway router.
pub fn app() -> Router {
    Router::new().route("/health", get(health))
}

/// Health endpoint.
pub async fn health() -> Json<Health> {
    Json(Health::ok("gateway"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_endpoint_reports_gateway() {
        let response = app()
            .oneshot(
                axum::http::Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        let health: Health = serde_json::from_slice(&bytes).expect("health json");
        assert_eq!(health.status, "ok");
        assert_eq!(health.service, "gateway");
    }
}
