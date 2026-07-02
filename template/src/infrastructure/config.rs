use std::env;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use anyhow::Result;
use config::{Config, Environment, File, FileFormat};
use dotenvy::dotenv;
use serde::Deserialize;

const DEFAULT_SERVER_HOST: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const DEFAULT_SERVER_PORT: u16 = 8080;
const DEFAULT_LOG_LEVEL: &str = "info";
const DEFAULT_REQUEST_TIMEOUT_MS: u64 = 30_000;
const DEFAULT_COMPRESSION_ENABLED: bool = true;
const DEFAULT_CORS_ALLOW_ORIGIN_ANY: bool = true;

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub server: ServerSettings,
    pub database: DatabaseSettings,
    pub logging: LoggingSettings,
    pub http: HttpSettings,
}

impl Settings {
    pub fn load() -> Result<Self> {
        dotenv().ok();
        let config = Config::builder()
            .add_source(
                File::new("config/default", FileFormat::Toml).required(false),
            )
            .add_source(Environment::with_prefix("APP").separator("__"))
            .build()?;

        let mut settings = config.try_deserialize::<Self>()?;
        if let Ok(database_url) = env::var("DATABASE_URL") {
            settings.database.url = database_url;
        }
        Ok(settings)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerSettings {
    #[serde(default = "default_server_host")]
    pub host: IpAddr,
    #[serde(default = "default_server_port")]
    pub port: u16,
}

impl ServerSettings {
    pub fn socket_addr(&self) -> SocketAddr {
        SocketAddr::from((self.host, self.port))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseSettings {
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingSettings {
    #[serde(default = "default_log_level")]
    pub level: String,
    #[serde(default)]
    pub file: LogFileSettings,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LogFileSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_log_directory")]
    pub directory: String,
    #[serde(default = "default_log_prefix")]
    pub prefix: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HttpSettings {
    #[serde(default = "default_request_timeout_ms")]
    pub request_timeout_ms: u64,
    #[serde(default = "default_compression_enabled")]
    pub compression_enabled: bool,
    #[serde(default)]
    pub cors: CorsSettings,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CorsSettings {
    #[serde(default = "default_cors_allow_origin_any")]
    pub allow_origin_any: bool,
}

impl Default for LogFileSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            directory: default_log_directory(),
            prefix: default_log_prefix(),
        }
    }
}

fn default_server_host() -> IpAddr {
    DEFAULT_SERVER_HOST
}

fn default_server_port() -> u16 {
    DEFAULT_SERVER_PORT
}

fn default_log_level() -> String {
    DEFAULT_LOG_LEVEL.to_owned()
}

fn default_log_directory() -> String {
    "logs".to_owned()
}

fn default_log_prefix() -> String {
    "app.log".to_owned()
}

fn default_request_timeout_ms() -> u64 {
    DEFAULT_REQUEST_TIMEOUT_MS
}

fn default_compression_enabled() -> bool {
    DEFAULT_COMPRESSION_ENABLED
}

fn default_cors_allow_origin_any() -> bool {
    DEFAULT_CORS_ALLOW_ORIGIN_ANY
}
