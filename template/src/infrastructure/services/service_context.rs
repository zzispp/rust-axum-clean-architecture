use std::sync::Arc;

use async_trait::async_trait;
use diesel::prelude::*;
use diesel::{insert_into, update};
use diesel_async::RunQueryDsl;
use tracing::info;

use crate::domain::error::CommonError;
use crate::domain::models::service_context::ServiceContext;
use crate::domain::services::service_context::ServiceContextService;
use crate::infrastructure::databases::postgresql::DBConn;
use crate::infrastructure::error::DieselRepositoryError;
use crate::infrastructure::models::service_context::ServiceContextDiesel;
use crate::infrastructure::telemetry::record_db_metrics;

#[derive(Clone)]
pub struct ServiceContextServiceImpl {
    pub pool: Arc<DBConn>,
}

impl ServiceContextServiceImpl {
    pub fn new(db: Arc<DBConn>) -> Self {
        Self { pool: db }
    }

    async fn find_service_context(&self) -> Result<Option<ServiceContext>, CommonError> {
        record_db_metrics("service_context_service", "find_service_context", async {
            use crate::infrastructure::schema::service_contexts::dsl::{id, service_contexts};

            let mut conn = self
                .pool
                .get()
                .await
                .map_err(DieselRepositoryError::from)
                .map_err(|err| CommonError::from(err.into_inner()))?;

            let result = service_contexts
                .filter(id.eq(1))
                .first::<ServiceContextDiesel>(&mut conn)
                .await
                .optional()
                .map_err(DieselRepositoryError::from)
                .map_err(|err| CommonError::from(err.into_inner()))?;

            Ok(result.map(Into::into))
        })
        .await
    }

    async fn create_service_context(&self) -> Result<ServiceContext, CommonError> {
        record_db_metrics("service_context_service", "create_service_context", async {
            use crate::infrastructure::schema::service_contexts::dsl::service_contexts;

            let mut conn = self
                .pool
                .get()
                .await
                .map_err(DieselRepositoryError::from)
                .map_err(|err| CommonError::from(err.into_inner()))?;

            insert_into(service_contexts)
                .values(ServiceContextDiesel {
                    id: 1,
                    maintenance: false,
                })
                .get_result::<ServiceContextDiesel>(&mut conn)
                .await
                .map(Into::into)
                .map_err(DieselRepositoryError::from)
                .map_err(|err| CommonError::from(err.into_inner()))
        })
        .await
    }
}

#[async_trait]
impl ServiceContextService for ServiceContextServiceImpl {
    async fn get_service_context(&self) -> Result<ServiceContext, CommonError> {
        if let Some(context) = self.find_service_context().await? {
            return Ok(context);
        }

        info!("service context does not exist, creating one");
        self.create_service_context().await
    }

    async fn update(&self, service_context: ServiceContext) -> Result<ServiceContext, CommonError> {
        record_db_metrics("service_context_service", "update", async {
            use crate::infrastructure::schema::service_contexts::dsl::{id, service_contexts};

            let service_context_diesel = ServiceContextDiesel::from(service_context);
            let mut conn = self
                .pool
                .get()
                .await
                .map_err(DieselRepositoryError::from)
                .map_err(|err| CommonError::from(err.into_inner()))?;

            update(service_contexts)
                .filter(id.eq(1))
                .set(service_context_diesel)
                .get_result::<ServiceContextDiesel>(&mut conn)
                .await
                .map(Into::into)
                .map_err(DieselRepositoryError::from)
                .map_err(|err| CommonError::from(err.into_inner()))
        })
        .await
    }

    async fn is_maintenance_active(&self) -> Result<bool, CommonError> {
        Ok(self.get_service_context().await?.maintenance)
    }
}
