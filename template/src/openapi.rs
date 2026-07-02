use utoipa::OpenApi;

use crate::api::dto::error::ErrorResponseDTO;
use crate::api::dto::todo::{CreateTodoDTO, TodoDTO, TodoListResponseDTO};
use crate::api::handlers::health::HealthResponseDTO;

#[derive(OpenApi)]
#[openapi(
    components(
        schemas(
            CreateTodoDTO,
            TodoDTO,
            TodoListResponseDTO,
            ErrorResponseDTO,
            HealthResponseDTO
        )
    ),
    tags(
        (name = "todo", description = "Todo CRUD endpoints"),
        (name = "system", description = "System endpoints")
    )
)]
pub struct ApiDoc;
