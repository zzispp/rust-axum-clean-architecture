use async_trait::async_trait;

use crate::domain::error::CommonError;
use crate::domain::models::service_context::ServiceContext;

#[async_trait]
pub trait ServiceContextService: 'static + Sync + Send {
    async fn get_service_context(&self) -> Result<ServiceContext, CommonError>;
    async fn update(&self, service_context: ServiceContext) -> Result<ServiceContext, CommonError>;
    async fn is_maintenance_active(&self) -> Result<bool, CommonError>;
}
