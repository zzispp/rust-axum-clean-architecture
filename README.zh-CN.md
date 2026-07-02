# Rust Axum Clean Architecture

[English](./README.md)

这是一个可复用的 Rust 后端模板，默认使用 `axum`、`diesel-async`、`utoipa`、`tracing` 和 Prometheus metrics，同时保留 Onion Architecture 的分层边界，把 domain、services、HTTP 和 infrastructure 清晰分开。

这个仓库现在以 `cargo-generate` 模板的形式发布。真正的项目骨架位于 [`template/`](./template) 子目录，仓库根目录保留模板说明、验证脚本和 GitHub 自动化，这些文件不会被拷进最终生成的项目。

## 模板特性

- `axum` HTTP 路由与提取器
- `utoipa + utoipa-axum + utoipa-scalar` OpenAPI 与文档页
- `tracing + tracing-subscriber` 结构化请求日志
- `tracing-appender` 可选每日滚动文件日志
- `metrics + metrics-exporter-prometheus` Prometheus 指标
- `tower-http` request id、trace、timeout、compression、CORS
- `diesel + diesel-async + diesel_migrations` PostgreSQL 数据访问
- maintenance 中间件
- `testcontainers` 驱动的集成测试

## 快速开始

如未安装 `cargo-generate`：

```bash
cargo install cargo-generate --locked
```

从 GitHub 生成项目：

```bash
cargo generate gh:zzispp/rust-axum-clean-architecture template
```

从本地克隆生成：

```bash
cargo generate --path /path/to/rust-axum-clean-architecture template
```

生成完成后进入目录，用 stable Rust 编译：

```bash
cd your-project-name
rustup run stable cargo build
```

## Stable Rust 验证

仓库内置了一个可重复执行的验证脚本，会先展开模板，再用当前 stable 工具链执行 `cargo build` 和 `cargo test`：

```bash
./scripts/validate-stable-template.sh
```

截至 2026-07-02，本仓库已按 Rust stable `1.96.1`（发布日期 2026-06-26）完成验证。

## 本地开发

在生成后的项目中先启动 PostgreSQL：

```bash
./scripts/run_postgres.sh
```

这个脚本会启动 `postgres:14`，并写入：

```bash
DATABASE_URL=postgresql://postgres:1234@127.0.0.1:5432/postgres
```

启动应用：

```bash
cargo run
```

默认监听地址是 `127.0.0.1:8080`。

## 默认接口

- `GET /health`
- `POST /todos`
- `GET /todos`
- `GET /todos/{id}`
- `DELETE /todos/{id}`
- `GET /openapi.json`
- `GET /docs`
- `GET /metrics`

`/docs` 提供 Scalar 文档页，`/openapi.json` 返回 OpenAPI 文档，`/metrics` 提供 Prometheus 文本格式指标。

## 架构说明

模板保持依赖方向始终向内：

- `domain`：业务模型、repository trait、service trait、通用错误
- `services`：具体业务服务实现
- `api`：handler、DTO、中间件、OpenAPI、HTTP 错误映射
- `infrastructure`：数据库、状态对象、telemetry、repository 实现

domain 层不依赖 `axum`、`diesel` 或任何具体运行时适配器。

## 可观测性

模板默认带有：

- 基于 `tracing` 的 stdout 请求日志
- 自动生成和传播的 `x-request-id`
- 通过 `logging.file.*` 控制的可选每日滚动文件日志
- Prometheus HTTP 指标：
  - `http_requests_total`
  - `http_request_duration_seconds`
  - `http_requests_in_flight`
- Prometheus DB 指标：
  - `db_queries_total`
  - `db_query_duration_seconds`

即使 maintenance 模式开启，`/metrics` 仍然可访问。

## 配置

模板通过 `config` crate 从 `config/default.toml` 加载配置。

默认配置项：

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

覆盖规则：

- `DATABASE_URL` 会覆盖 `database.url`
- 其他项可以通过 `APP__...` 形式覆盖

例如：

```bash
APP__SERVER__PORT=3000
APP__LOGGING__LEVEL=debug
APP__LOGGING__FILE__ENABLED=true
```

## 测试

在生成后的项目中执行：

```bash
cargo test
```

当前已经覆盖：

- todo CRUD
- maintenance 模式行为
- OpenAPI 与 Scalar 路由
- CORS、gzip、timeout 行为
- 基于 reqwest 的 TCP smoke test
- Prometheus 指标暴露
- 文件日志 builder 行为
