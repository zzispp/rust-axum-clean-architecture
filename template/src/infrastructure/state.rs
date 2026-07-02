use std::sync::Arc;

use crate::container::Container;
use crate::domain::services::service_context::ServiceContextService;
use crate::domain::services::todo::TodoService;
use crate::infrastructure::config::Settings;

#[derive(Clone)]
pub struct AppState {
    pub todo_service: Arc<dyn TodoService>,
    pub service_context_service: Arc<dyn ServiceContextService>,
    pub settings: Arc<Settings>,
}

impl From<Arc<Container>> for AppState {
    fn from(container: Arc<Container>) -> Self {
        Self {
            todo_service: container.todo_service.clone(),
            service_context_service: container.service_context_service.clone(),
            settings: container.settings.clone(),
        }
    }
}
