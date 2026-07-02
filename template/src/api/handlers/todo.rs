use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::{TypedHeader, headers::UserAgent};
use validator::Validate;

use crate::api::dto::error::ErrorResponseDTO;
use crate::api::dto::todo::{CreateTodoDTO, TodoDTO, TodoListResponseDTO};
use crate::api::extractors::ApiJson;
use crate::domain::error::ApiError;
use crate::domain::repositories::todo::TodoQueryParams;
use crate::infrastructure::state::AppState;

#[utoipa::path(
    post,
    path = "/todos",
    tag = "todo",
    request_body = CreateTodoDTO,
    responses(
        (status = CREATED, description = "Todo created", body = TodoDTO),
        (status = BAD_REQUEST, description = "Validation error", body = ErrorResponseDTO)
    )
)]
pub async fn create_todo_handler(
    State(state): State<AppState>,
    user_agent: Option<TypedHeader<UserAgent>>,
    ApiJson(payload): ApiJson<CreateTodoDTO>,
) -> Result<(StatusCode, Json<TodoDTO>), ApiError> {
    let _ = user_agent;
    payload
        .validate()
        .map_err(|err| ApiError::bad_request(err.to_string()))?;

    let todo = state.todo_service.create(payload.into()).await?;
    Ok((StatusCode::CREATED, Json(todo.into())))
}

#[utoipa::path(
    get,
    path = "/todos",
    tag = "todo",
    params(TodoQueryParams),
    responses(
        (status = OK, description = "List todos", body = TodoListResponseDTO)
    )
)]
pub async fn list_todos_handler(
    State(state): State<AppState>,
    Query(params): Query<TodoQueryParams>,
) -> Result<Json<TodoListResponseDTO>, ApiError> {
    let selection = state.todo_service.list(params).await?;
    Ok(Json(selection.into()))
}

#[utoipa::path(
    get,
    path = "/todos/{id}",
    tag = "todo",
    params(
        ("id" = i32, Path, description = "Todo id")
    ),
    responses(
        (status = OK, description = "Found todo", body = TodoDTO)
    )
)]
pub async fn get_todo_handler(
    State(state): State<AppState>,
    Path(todo_id): Path<i32>,
) -> Result<Json<TodoDTO>, ApiError> {
    let todo = state.todo_service.get(todo_id).await?;
    Ok(Json(todo.into()))
}

#[utoipa::path(
    delete,
    path = "/todos/{id}",
    tag = "todo",
    params(
        ("id" = i32, Path, description = "Todo id")
    ),
    responses(
        (status = NO_CONTENT, description = "Todo deleted")
    )
)]
pub async fn delete_todo_handler(
    State(state): State<AppState>,
    Path(todo_id): Path<i32>,
) -> Result<StatusCode, ApiError> {
    state.todo_service.delete(todo_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
