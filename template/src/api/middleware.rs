use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use tracing::info;

use crate::domain::error::ApiError;
use crate::infrastructure::state::AppState;

pub async fn maintenance_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if state.service_context_service.is_maintenance_active().await? {
        info!("service is in maintenance mode");
        return Err(ApiError::service_unavailable("service is in maintenance mode"));
    }

    Ok(next.run(request).await)
}
