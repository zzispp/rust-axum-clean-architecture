use axum::Json;
use axum_extra::{TypedHeader, headers::UserAgent};
use serde::Serialize;
use tokio::time::{Duration, sleep};
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponseDTO {
    pub status: &'static str,
    pub user_agent: Option<String>,
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "system",
    responses(
        (status = OK, description = "Health check response", body = HealthResponseDTO)
    )
)]
pub async fn health_handler(
    user_agent: Option<TypedHeader<UserAgent>>,
) -> Json<HealthResponseDTO> {
    Json(HealthResponseDTO {
        status: "ok",
        user_agent: user_agent.map(|header| header.to_string()),
    })
}

pub async fn slow_health_handler() -> Json<HealthResponseDTO> {
    sleep(Duration::from_millis(50)).await;
    Json(HealthResponseDTO {
        status: "ok",
        user_agent: None,
    })
}
