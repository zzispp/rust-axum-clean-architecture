use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponseDTO {
    pub message: String,
    pub code: u32,
}
