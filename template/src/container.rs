use std::sync::Arc;
use std::net::{IpAddr, Ipv4Addr};

use anyhow::Result;

use crate::domain::repositories::todo::TodoRepository;
use crate::domain::services::service_context::ServiceContextService;
use crate::domain::services::todo::TodoService;
use crate::infrastructure::config::Settings;
use crate::infrastructure::databases::postgresql::{db_pool, DBConn};
use crate::infrastructure::repositories::todo::TodoDieselRepository;
use crate::infrastructure::services::service_context::ServiceContextServiceImpl;
use crate::services::todo::TodoServiceImpl;

pub struct Container {
    pub todo_service: Arc<dyn TodoService>,
    pub service_context_service: Arc<dyn ServiceContextService>,
    pub settings: Arc<Settings>,
}

impl Container {
    pub async fn new(settings: &Settings) -> Result<Self> {
        let pool = Arc::new(db_pool(&settings.database).await?);
        Ok(Self::from_pool_and_settings(pool, Arc::new(settings.clone())))
    }

    pub fn from_pool(pool: Arc<DBConn>) -> Self {
        let settings = Arc::new(default_settings());
        Self::from_pool_and_settings(pool, settings)
    }

    pub fn from_pool_and_settings(pool: Arc<DBConn>, settings: Arc<Settings>) -> Self {
        let todo_repository: Arc<dyn TodoRepository> =
            Arc::new(TodoDieselRepository::new(pool.clone()));
        let todo_service: Arc<dyn TodoService> =
            Arc::new(TodoServiceImpl::new(todo_repository));
        let service_context_service: Arc<dyn ServiceContextService> =
            Arc::new(ServiceContextServiceImpl::new(pool));

        Self {
            todo_service,
            service_context_service,
            settings,
        }
    }
}

fn default_settings() -> Settings {
    Settings {
        server: crate::infrastructure::config::ServerSettings {
            host: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: 8080,
        },
        database: crate::infrastructure::config::DatabaseSettings {
            url: String::new(),
        },
        logging: crate::infrastructure::config::LoggingSettings {
            level: "info".to_owned(),
            file: crate::infrastructure::config::LogFileSettings::default(),
        },
        http: crate::infrastructure::config::HttpSettings {
            request_timeout_ms: 30_000,
            compression_enabled: true,
            cors: crate::infrastructure::config::CorsSettings {
                allow_origin_any: true,
            },
        },
    }
}
