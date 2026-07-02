use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::domain::models::todo::{CreateTodo, Todo};
use crate::domain::repositories::repository::ResultPaging;

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct CreateTodoDTO {
    #[validate(length(min = 1, max = 255))]
    pub title: String,
    #[validate(length(min = 1, max = 4096))]
    pub description: String,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct TodoDTO {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub completed: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TodoListResponseDTO {
    pub total: i64,
    pub items: Vec<TodoDTO>,
}

impl From<Todo> for TodoDTO {
    fn from(value: Todo) -> Self {
        Self {
            id: value.id,
            title: value.title,
            description: value.description,
            completed: value.completed,
        }
    }
}

impl From<CreateTodoDTO> for CreateTodo {
    fn from(value: CreateTodoDTO) -> Self {
        Self {
            title: value.title,
            description: value.description,
        }
    }
}

impl From<CreateTodo> for CreateTodoDTO {
    fn from(value: CreateTodo) -> Self {
        Self {
            title: value.title,
            description: value.description,
        }
    }
}

impl From<ResultPaging<Todo>> for TodoListResponseDTO {
    fn from(value: ResultPaging<Todo>) -> Self {
        Self {
            total: value.total,
            items: value.items.into_iter().map(Into::into).collect(),
        }
    }
}
