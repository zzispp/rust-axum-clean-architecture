use diesel;
use diesel::prelude::*;
use crate::domain::models::todo::{CreateTodo, Todo};
use crate::infrastructure::schema::todos;

#[derive(Queryable)]
pub struct TodoDiesel {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub completed: bool,
}

// Factory method for creating a new TodoDiesel from a Todo
impl From<Todo> for TodoDiesel {
    fn from(t: Todo) -> Self {
        TodoDiesel {
            id: t.id,
            title: t.title,
            description: t.description,
            completed: t.completed,
        }
    }
}

#[derive(Insertable)]
#[diesel(table_name = todos)]
pub struct CreateTodoDiesel {
    pub title: String,
    pub description: String,
}

// Factory method for creating a new Todo from a TodoDiesel
impl From<TodoDiesel> for Todo {
    fn from(value: TodoDiesel) -> Self {
        Todo {
            id: value.id,
            title: value.title,
            description: value.description,
            completed: value.completed,
        }
    }
}

impl From<CreateTodo> for CreateTodoDiesel {
    fn from(t: CreateTodo) -> Self {
        CreateTodoDiesel {
            title: t.title,
            description: t.description,
        }
    }
}

impl From<CreateTodoDiesel> for Todo {
    fn from(value: CreateTodoDiesel) -> Self {
        Todo {
            id: 0,
            title: value.title,
            description: value.description,
            completed: false,
        }
    }
}
