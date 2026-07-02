use std::sync::Arc;

use async_trait::async_trait;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;

use crate::domain::models::todo::{CreateTodo, Todo};
use crate::domain::repositories::repository::{QueryParams, RepositoryResult, ResultPaging};
use crate::domain::repositories::todo::{TodoQueryParams, TodoRepository};
use crate::infrastructure::databases::postgresql::DBConn;
use crate::infrastructure::error::DieselRepositoryError;
use crate::infrastructure::models::todo::{CreateTodoDiesel, TodoDiesel};
use crate::infrastructure::telemetry::record_db_metrics;

pub struct TodoDieselRepository {
    pub pool: Arc<DBConn>,
}

impl TodoDieselRepository {
    pub fn new(db: Arc<DBConn>) -> Self {
        Self { pool: db }
    }
}

#[async_trait]
impl TodoRepository for TodoDieselRepository {
    async fn create(&self, new_todo: &CreateTodo) -> RepositoryResult<Todo> {
        record_db_metrics("todo_repository", "create", async {
            use crate::infrastructure::schema::todos::dsl::todos;

            let new_todo_diesel = CreateTodoDiesel::from(new_todo.clone());
            let mut conn = self
                .pool
                .get()
                .await
                .map_err(DieselRepositoryError::from)
                .map_err(DieselRepositoryError::into_inner)?;

            diesel::insert_into(todos)
                .values(new_todo_diesel)
                .get_result::<TodoDiesel>(&mut conn)
                .await
                .map(Into::into)
                .map_err(DieselRepositoryError::from)
                .map_err(DieselRepositoryError::into_inner)
        })
        .await
    }

    async fn list(&self, params: TodoQueryParams) -> RepositoryResult<ResultPaging<Todo>> {
        record_db_metrics("todo_repository", "list", async {
            use crate::infrastructure::schema::todos::dsl::todos;

            let mut conn = self
                .pool
                .get()
                .await
                .map_err(DieselRepositoryError::from)
                .map_err(DieselRepositoryError::into_inner)?;

            let items = todos
                .limit(params.limit())
                .offset(params.offset())
                .load::<TodoDiesel>(&mut conn)
                .await
                .map_err(DieselRepositoryError::from)
                .map_err(DieselRepositoryError::into_inner)?;

            Ok(ResultPaging {
                total: items.len() as i64,
                items: items.into_iter().map(Into::into).collect(),
            })
        })
        .await
    }

    async fn get(&self, todo_id: i32) -> RepositoryResult<Todo> {
        record_db_metrics("todo_repository", "get", async {
            use crate::infrastructure::schema::todos::dsl::{id, todos};

            let mut conn = self
                .pool
                .get()
                .await
                .map_err(DieselRepositoryError::from)
                .map_err(DieselRepositoryError::into_inner)?;

            todos
                .filter(id.eq(todo_id))
                .first::<TodoDiesel>(&mut conn)
                .await
                .map(Into::into)
                .map_err(DieselRepositoryError::from)
                .map_err(DieselRepositoryError::into_inner)
        })
        .await
    }

    async fn delete(&self, todo_id: i32) -> RepositoryResult<()> {
        record_db_metrics("todo_repository", "delete", async {
            use crate::infrastructure::schema::todos::dsl::{id, todos};

            let mut conn = self
                .pool
                .get()
                .await
                .map_err(DieselRepositoryError::from)
                .map_err(DieselRepositoryError::into_inner)?;

            diesel::delete(todos)
                .filter(id.eq(todo_id))
                .execute(&mut conn)
                .await
                .map_err(DieselRepositoryError::from)
                .map_err(DieselRepositoryError::into_inner)?;

            Ok(())
        })
        .await
    }
}
