use axum::Json;
use axum::Router;
use serde_json::Value;
use utoipa::openapi::OpenApi;
use utoipa_scalar::{Scalar, Servable};

use crate::infrastructure::state::AppState;

pub fn scalar_router(openapi: OpenApi) -> Router<AppState> {
    Router::new()
        .route(
            "/openapi.json",
            axum::routing::get({
                let openapi = openapi.clone();
                move || async move { Json::<Value>(serde_json::to_value(&openapi).expect("openapi should serialize")) }
            }),
        )
        .merge(Scalar::with_url("/docs", openapi))
}
