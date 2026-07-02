use anyhow::Result;
use diesel_async::pooled_connection::bb8::Pool;
use diesel_async::pooled_connection::AsyncDieselConnectionManager;
use diesel_async::AsyncPgConnection;
use dotenvy::dotenv;
use crate::infrastructure::config::DatabaseSettings;

pub type DBConn = Pool<AsyncPgConnection>;

pub async fn db_pool(settings: &DatabaseSettings) -> Result<DBConn> {
    dotenv().ok();
    db_pool_from_url(&settings.url).await
}

pub async fn db_pool_from_url(database_url: &str) -> Result<DBConn> {
    let manager =
        AsyncDieselConnectionManager::<AsyncPgConnection>::new(database_url.to_owned());
    Pool::builder().build(manager).await.map_err(Into::into)
}
