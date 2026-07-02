use std::sync::OnceLock;
use std::time::Instant;

use anyhow::{Result, anyhow};
use axum::extract::MatchedPath;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use metrics::{counter, gauge, histogram};
use metrics_exporter_prometheus::{Matcher, PrometheusBuilder, PrometheusHandle};
use tracing_appender::non_blocking::NonBlocking;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::writer::MakeWriterExt;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::infrastructure::config::{LogFileSettings, LoggingSettings};

const METRICS_ROUTE: &str = "/metrics";
const UNMATCHED_ROUTE: &str = "unmatched";
const HTTP_REQUESTS_TOTAL: &str = "http_requests_total";
const HTTP_REQUEST_DURATION_SECONDS: &str = "http_request_duration_seconds";
const HTTP_REQUESTS_IN_FLIGHT: &str = "http_requests_in_flight";
const DB_QUERIES_TOTAL: &str = "db_queries_total";
const DB_QUERY_DURATION_SECONDS: &str = "db_query_duration_seconds";
const HTTP_HISTOGRAM_BUCKETS: [f64; 11] =
    [0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0];
const DB_HISTOGRAM_BUCKETS: [f64; 9] =
    [0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0];

static METRICS_HANDLE: OnceLock<PrometheusHandle> = OnceLock::new();

pub fn init_tracing(settings: &LoggingSettings) -> Result<Option<WorkerGuard>> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(settings.level.clone()));
    let stdout_layer = tracing_subscriber::fmt::layer()
        .with_target(false)
        .compact()
        .with_writer(std::io::stdout.with_max_level(tracing::Level::TRACE));

    if let Some((file_writer, guard)) = build_file_writer(&settings.file)? {
        let file_layer = tracing_subscriber::fmt::layer()
            .with_target(false)
            .compact()
            .with_ansi(false)
            .with_writer(file_writer);
        tracing_subscriber::registry()
            .with(filter)
            .with(stdout_layer)
            .with(file_layer)
            .init();
        return Ok(Some(guard));
    }

    tracing_subscriber::registry()
        .with(filter)
        .with(stdout_layer)
        .init();
    Ok(None)
}

pub fn init_metrics() -> Result<PrometheusHandle> {
    if let Some(handle) = METRICS_HANDLE.get() {
        return Ok(handle.clone());
    }

    let handle = PrometheusBuilder::new()
        .set_buckets_for_metric(
            Matcher::Full(HTTP_REQUEST_DURATION_SECONDS.into()),
            &HTTP_HISTOGRAM_BUCKETS,
        )?
        .set_buckets_for_metric(
            Matcher::Full(DB_QUERY_DURATION_SECONDS.into()),
            &DB_HISTOGRAM_BUCKETS,
        )?
        .install_recorder()?;

    let _ = METRICS_HANDLE.set(handle.clone());
    Ok(handle)
}

pub async fn metrics_handler(handle: PrometheusHandle) -> impl IntoResponse {
    (
        StatusCode::OK,
        [("content-type", "text/plain; version=0.0.4; charset=utf-8")],
        handle.render(),
    )
}

pub async fn metrics_middleware(request: Request, next: Next) -> Response {
    let method = request.method().as_str().to_owned();
    let route = matched_route(request.extensions().get::<MatchedPath>());
    let should_record = route != METRICS_ROUTE;

    let start = Instant::now();
    if should_record {
        gauge!(HTTP_REQUESTS_IN_FLIGHT, "method" => method.clone(), "route" => route.clone())
            .increment(1.0);
    }

    let response = next.run(request).await;
    if !should_record {
        return response;
    }

    let status = response.status().as_u16().to_string();
    let elapsed = start.elapsed().as_secs_f64();
    counter!(
        HTTP_REQUESTS_TOTAL,
        "method" => method.clone(),
        "route" => route.clone(),
        "status" => status.clone()
    )
    .increment(1);
    histogram!(
        HTTP_REQUEST_DURATION_SECONDS,
        "method" => method.clone(),
        "route" => route.clone(),
        "status" => status.clone()
    )
    .record(elapsed);
    gauge!(HTTP_REQUESTS_IN_FLIGHT, "method" => method, "route" => route).decrement(1.0);

    response
}

pub async fn record_db_metrics<F, T, E>(
    component: &'static str,
    operation: &'static str,
    action: F,
) -> Result<T, E>
where
    F: std::future::Future<Output = Result<T, E>>,
{
    let started_at = Instant::now();
    let result = action.await;
    let status = if result.is_ok() { "ok" } else { "error" };

    counter!(
        DB_QUERIES_TOTAL,
        "component" => component,
        "operation" => operation,
        "status" => status
    )
    .increment(1);
    histogram!(
        DB_QUERY_DURATION_SECONDS,
        "component" => component,
        "operation" => operation,
        "status" => status
    )
    .record(started_at.elapsed().as_secs_f64());

    result
}

fn build_file_writer(
    settings: &LogFileSettings,
) -> Result<Option<(NonBlocking, WorkerGuard)>> {
    if !settings.enabled {
        return Ok(None);
    }

    if settings.directory.trim().is_empty() {
        return Err(anyhow!("logging.file.directory must not be empty"));
    }
    if settings.prefix.trim().is_empty() {
        return Err(anyhow!("logging.file.prefix must not be empty"));
    }

    let file_appender = tracing_appender::rolling::daily(&settings.directory, &settings.prefix);
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    Ok(Some((non_blocking, guard)))
}

fn matched_route(matched_path: Option<&MatchedPath>) -> String {
    let route = matched_path.map(MatchedPath::as_str).unwrap_or(UNMATCHED_ROUTE);
    route.to_owned()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::build_file_writer;
    use crate::infrastructure::config::LogFileSettings;

    #[test]
    fn file_logging_builder_creates_directory() {
        let directory = tempdir().expect("temp dir should create");
        let log_directory = directory.path().join("logs");
        let settings = LogFileSettings {
            enabled: true,
            directory: log_directory.to_string_lossy().into_owned(),
            prefix: "app.log".to_owned(),
        };

        let _writer = build_file_writer(&settings).expect("file writer should build");

        assert!(fs::metadata(&log_directory).is_ok());
    }
}
