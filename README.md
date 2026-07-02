# Rust Axum Clean Architecture

[中文说明](./README.zh-CN.md)

A reusable Rust backend template built with `axum`, `diesel-async`, `utoipa`, `tracing`, and Prometheus metrics, while keeping a clean Onion Architecture boundary between domain, services, HTTP, and infrastructure.

This repository is published as a `cargo-generate` template. The actual project scaffold lives in the [`template/`](./template) subdirectory so the repository can keep template docs, validation scripts, and GitHub automation at the root without copying them into generated projects.

## Highlights

- `axum` for HTTP routing and extractors
- `utoipa + utoipa-axum + utoipa-scalar` for OpenAPI and docs
- `tracing + tracing-subscriber` for structured request logging
- Optional rolling file logs via `tracing-appender`
- Prometheus metrics via `metrics + metrics-exporter-prometheus`
- `tower-http` request id, tracing, timeout, compression, and CORS
- `diesel + diesel-async + diesel_migrations` for PostgreSQL access
- Maintenance middleware
- `testcontainers`-based integration tests

## Quick Start

Install `cargo-generate` if needed:

```bash
cargo install cargo-generate --locked
```

Generate a project from GitHub:

```bash
cargo generate gh:zzispp/rust-axum-clean-architecture template
```

Generate from a local clone:

```bash
cargo generate --path /path/to/rust-axum-clean-architecture template
```

Then move into the generated project and build it with stable Rust:

```bash
cd your-project-name
rustup run stable cargo build
```

## Stable Rust Validation

This repository includes a repeatable validation script that expands the template and runs `cargo build` plus `cargo test` with the current stable toolchain:

```bash
./scripts/validate-stable-template.sh
```

As of 2026-07-02, this repository is validated against Rust stable `1.96.1` (released 2026-06-26).

## Local Development

Start PostgreSQL inside the generated project:

```bash
./scripts/run_postgres.sh
```

That script starts `postgres:14` and writes:

```bash
DATABASE_URL=postgresql://postgres:1234@127.0.0.1:5432/postgres
```

Run the app:

```bash
cargo run
```

The default listen address is `127.0.0.1:8080`.

## Default Endpoints

- `GET /health`
- `POST /todos`
- `GET /todos`
- `GET /todos/{id}`
- `DELETE /todos/{id}`
- `GET /openapi.json`
- `GET /docs`
- `GET /metrics`

`/docs` serves Scalar, `/openapi.json` returns the OpenAPI document, and `/metrics` exposes Prometheus text format metrics.

## Architecture

The template keeps dependency direction pointed inward:

- `domain`: business models, repository traits, service traits, shared errors
- `services`: concrete business service implementations
- `api`: handlers, DTOs, middleware, OpenAPI, HTTP error mapping
- `infrastructure`: database, state, telemetry, repository implementations

The domain layer does not depend on `axum`, `diesel`, or any concrete runtime adapter.

## Observability

The template includes:

- stdout request logs through `tracing`
- automatic `x-request-id` generation and propagation
- optional daily rolling file logs with `logging.file.*`
- Prometheus HTTP metrics:
  - `http_requests_total`
  - `http_request_duration_seconds`
  - `http_requests_in_flight`
- Prometheus DB metrics:
  - `db_queries_total`
  - `db_query_duration_seconds`

`/metrics` stays available even when maintenance mode is enabled.

## Configuration

Configuration is loaded through the `config` crate from `config/default.toml`.

Default keys:

- `server.host`
- `server.port`
- `logging.level`
- `logging.file.enabled`
- `logging.file.directory`
- `logging.file.prefix`
- `database.url`
- `http.request_timeout_ms`
- `http.compression_enabled`
- `http.cors.allow_origin_any`

Overrides:

- `DATABASE_URL` overrides `database.url`
- other values can be overridden with `APP__...`

Example:

```bash
APP__SERVER__PORT=3000
APP__LOGGING__LEVEL=debug
APP__LOGGING__FILE__ENABLED=true
```

## Testing

Inside a generated project:

```bash
cargo test
```

Current coverage includes:

- todo CRUD
- maintenance mode behavior
- OpenAPI and Scalar routes
- CORS, gzip, and timeout behavior
- reqwest-based TCP smoke tests
- Prometheus metrics exposure
- file log builder behavior
