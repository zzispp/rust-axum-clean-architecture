use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::Response;
use diesel_async::{AsyncConnection, AsyncMigrationHarness, AsyncPgConnection};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use http_body_util::BodyExt;
use serde_json::Value;
use testcontainers::core::IntoContainerPort;
use testcontainers::runners::AsyncRunner;
use testcontainers::{ContainerAsync, GenericImage, ImageExt};
use tokio::sync::Mutex;

use crate::container::Container;
use crate::create_app::create_app;
use crate::infrastructure::config::{
    CorsSettings, DatabaseSettings, HttpSettings, LogFileSettings, LoggingSettings,
    ServerSettings, Settings,
};
use crate::infrastructure::databases::postgresql::db_pool_from_url;
use crate::infrastructure::state::AppState;
use crate::infrastructure::telemetry::init_metrics;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("./migrations");
const DATABASE_READY_TIMEOUT_SECS: u64 = 30;
const DATABASE_READY_POLL_MILLIS: u64 = 250;
const DEFAULT_REQUEST_TIMEOUT_MILLIS: u64 = 30_000;

pub struct TestApp {
    pub app: axum::Router,
    pub state: AppState,
    pub _postgres: ContainerAsync<GenericImage>,
}

pub fn test_lock() -> &'static Mutex<()> {
    static TEST_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    TEST_LOCK.get_or_init(|| Mutex::new(()))
}

pub async fn body_bytes(response: Response<Body>) -> Vec<u8> {
    response
        .into_body()
        .collect()
        .await
        .expect("body should collect")
        .to_bytes()
        .to_vec()
}

pub async fn body_json(response: Response<Body>) -> Value {
    serde_json::from_slice(&body_bytes(response).await).expect("body should deserialize")
}

pub async fn body_string(response: Response<Body>) -> String {
    String::from_utf8(body_bytes(response).await).expect("body should be utf8")
}

pub async fn setup_app() -> TestApp {
    setup_app_with_timeout(DEFAULT_REQUEST_TIMEOUT_MILLIS).await
}

pub async fn setup_app_with_timeout(request_timeout_ms: u64) -> TestApp {
    let image = GenericImage::new("postgres", "16-alpine")
        .with_exposed_port(5432.tcp())
        .with_env_var("POSTGRES_USER", "postgres")
        .with_env_var("POSTGRES_PASSWORD", "postgres")
        .with_env_var("POSTGRES_DB", "postgres");
    let postgres = image.start().await.expect("postgres container should start");
    let connection_string = format!(
        "postgres://postgres:postgres@127.0.0.1:{}/postgres",
        postgres
            .get_host_port_ipv4(5432.tcp())
            .await
            .expect("postgres port should map")
    );
    wait_for_database(&connection_string).await;

    let pool = db_pool_from_url(&connection_string)
        .await
        .expect("db pool should initialize");
    let migration_connection = AsyncPgConnection::establish(&connection_string)
        .await
        .expect("db connection should establish");
    let mut harness = AsyncMigrationHarness::new(migration_connection);
    harness
        .run_pending_migrations(MIGRATIONS)
        .expect("migrations should run");

    let settings = Arc::new(test_settings(&connection_string, request_timeout_ms));
    let container = Arc::new(Container::from_pool_and_settings(Arc::new(pool), settings));
    let prometheus_handle = init_metrics().expect("metrics should initialize");
    let state = AppState::from(container.clone());
    TestApp {
        app: create_app(container, prometheus_handle),
        state,
        _postgres: postgres,
    }
}

async fn wait_for_database(connection_string: &str) {
    let deadline = Instant::now() + Duration::from_secs(DATABASE_READY_TIMEOUT_SECS);
    loop {
        match AsyncPgConnection::establish(connection_string).await {
            Ok(_) => return,
            Err(error) if Instant::now() < deadline => {
                let _ = error;
                tokio::time::sleep(Duration::from_millis(DATABASE_READY_POLL_MILLIS)).await;
            }
            Err(error) => {
                panic!("database should be ready before timeout: {error}");
            }
        }
    }
}

fn test_settings(connection_string: &str, request_timeout_ms: u64) -> Settings {
    Settings {
        server: ServerSettings {
            host: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: 8080,
        },
        database: DatabaseSettings {
            url: connection_string.to_owned(),
        },
        logging: LoggingSettings {
            level: "info".to_owned(),
            file: LogFileSettings::default(),
        },
        http: HttpSettings {
            request_timeout_ms,
            compression_enabled: true,
            cors: CorsSettings {
                allow_origin_any: true,
            },
        },
    }
}
