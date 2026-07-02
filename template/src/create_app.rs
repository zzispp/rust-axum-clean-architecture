use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::routing::get;
use axum::Router;
use axum::middleware;
use metrics_exporter_prometheus::PrometheusHandle;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{Any, CorsLayer};
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::{Level, info_span};
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::container::Container;
use crate::infrastructure::config::{CorsSettings, HttpSettings};
use crate::infrastructure::state::AppState;
use crate::infrastructure::telemetry::metrics_middleware;
use crate::openapi::ApiDoc;

pub fn create_app(container: Arc<Container>, prometheus_handle: PrometheusHandle) -> Router {
    let state = AppState::from(container);
    let http = state.settings.http.clone();
    let (router, openapi) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(crate::api::handlers::health::health_handler))
        .routes(routes!(
            crate::api::handlers::todo::create_todo_handler,
            crate::api::handlers::todo::list_todos_handler
        ))
        .routes(routes!(
            crate::api::handlers::todo::get_todo_handler,
            crate::api::handlers::todo::delete_todo_handler
        ))
        .route(
            "/health/slow",
            axum::routing::get(crate::api::handlers::health::slow_health_handler),
        )
        .split_for_parts();

    let business_routes = router
        .merge(crate::api::docs::scalar_router(openapi))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            crate::api::middleware::maintenance_middleware,
        ));
    let metrics_routes = Router::new().route(
        "/metrics",
        get({
            let handle = prometheus_handle.clone();
            move || crate::infrastructure::telemetry::metrics_handler(handle.clone())
        }),
    );

    business_routes
        .merge(metrics_routes)
        .layer(middleware::from_fn(metrics_middleware))
        .layer(build_timeout_layer(&http))
        .layer(build_compression_layer(&http))
        .layer(build_cors_layer(&http.cors))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &Request<Body>| {
                    let request_id = request
                        .headers()
                        .get("x-request-id")
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("missing");

                    info_span!(
                        "http_request",
                        method = %request.method(),
                        path = %request.uri().path(),
                        request_id = %request_id
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .with_state(state)
}

fn build_timeout_layer(http: &HttpSettings) -> TimeoutLayer {
    TimeoutLayer::with_status_code(
        StatusCode::REQUEST_TIMEOUT,
        Duration::from_millis(http.request_timeout_ms),
    )
}

fn build_compression_layer(http: &HttpSettings) -> CompressionLayer {
    if http.compression_enabled {
        CompressionLayer::new()
    } else {
        CompressionLayer::new().no_gzip()
    }
}

fn build_cors_layer(cors: &CorsSettings) -> CorsLayer {
    let methods = [
        Method::GET,
        Method::POST,
        Method::DELETE,
        Method::OPTIONS,
    ];

    let mut layer = CorsLayer::new()
        .allow_methods(methods)
        .allow_headers(Any);

    if cors.allow_origin_any {
        layer = layer.allow_origin(Any);
    }

    layer
}
