#[cfg(test)]
mod test_todo_controllers {
    use axum::body::Body;
    use axum::http::{Request, StatusCode, header};
    use reqwest::Client;
    use serde_json::json;
    use tokio::net::TcpListener;
    use tower::util::ServiceExt;

    use axum::serve;
    use crate::domain::models::service_context::ServiceContext;
    use crate::tests::api::support::{
        body_bytes, body_json, setup_app, setup_app_with_timeout, test_lock,
    };

    const TIMEOUT_TEST_REQUEST_TIMEOUT_MILLIS: u64 = 10;

    #[tokio::test(flavor = "multi_thread")]
    async fn todo_crud_and_docs_work() {
        let _guard = test_lock().lock().await;
        let test_app = setup_app().await;
        let app = test_app.app.clone();
        let request_body = json!({
            "title": "test todo",
            "description": "Test description"
        });

        let create_request = Request::builder()
            .method("POST")
            .uri("/todos")
            .header("content-type", "application/json")
            .body(Body::from(request_body.to_string()))
            .expect("request should build");
        let create_response = app
            .clone()
            .oneshot(create_request)
            .await
            .expect("create request should succeed");
        let create_status = create_response.status();
        let create_headers = create_response.headers().clone();
        let create_body = body_bytes(create_response).await;
        assert_eq!(
            create_status,
            StatusCode::CREATED,
            "unexpected create response body: {}",
            String::from_utf8_lossy(&create_body)
        );
        assert!(create_headers.contains_key("x-request-id"));
        let todo: serde_json::Value =
            serde_json::from_slice(&create_body).expect("todo body should deserialize");
        let todo_id = todo["id"].as_i64().expect("id should exist");

        let get_request = Request::builder()
            .uri(format!("/todos/{todo_id}"))
            .body(Body::empty())
            .expect("request should build");
        let get_response = app
            .clone()
            .oneshot(get_request)
            .await
            .expect("get request should succeed");
        assert_eq!(get_response.status(), StatusCode::OK);

        let list_request = Request::builder()
            .uri("/todos")
            .body(Body::empty())
            .expect("request should build");
        let list_response = app
            .clone()
            .oneshot(list_request)
            .await
            .expect("list request should succeed");
        assert_eq!(list_response.status(), StatusCode::OK);
        let todos = body_json(list_response).await;
        assert_eq!(todos["items"].as_array().expect("items array").len(), 1);

        let docs_request = Request::builder()
            .uri("/openapi.json")
            .body(Body::empty())
            .expect("request should build");
        let docs_response = app
            .clone()
            .oneshot(docs_request)
            .await
            .expect("docs request should succeed");
        assert_eq!(docs_response.status(), StatusCode::OK);

        let scalar_request = Request::builder()
            .uri("/docs")
            .body(Body::empty())
            .expect("request should build");
        let scalar_response = app
            .clone()
            .oneshot(scalar_request)
            .await
            .expect("scalar docs request should succeed");
        assert_eq!(scalar_response.status(), StatusCode::OK);

        let delete_request = Request::builder()
            .method("DELETE")
            .uri(format!("/todos/{todo_id}"))
            .body(Body::empty())
            .expect("request should build");
        let delete_response = app
            .clone()
            .oneshot(delete_request)
            .await
            .expect("delete request should succeed");
        assert_eq!(delete_response.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn maintenance_mode_returns_service_unavailable() {
        let _guard = test_lock().lock().await;
        let test_app = setup_app().await;
        let app = test_app.app.clone();
        let state = test_app.state.clone();
        let mut service_context = state
            .service_context_service
            .get_service_context()
            .await
            .expect("service context should load");
        service_context.maintenance = true;

        state
            .service_context_service
            .update(ServiceContext {
                id: service_context.id,
                maintenance: service_context.maintenance,
            })
            .await
            .expect("service context should update");

        let request = Request::builder()
            .uri("/todos")
            .body(Body::empty())
            .expect("request should build");
        let response = app
            .clone()
            .oneshot(request)
            .await
            .expect("maintenance request should succeed");

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let payload = body_json(response).await;
        assert_eq!(payload["code"], 3);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn invalid_json_reports_field_path() {
        let _guard = test_lock().lock().await;
        let test_app = setup_app().await;
        let app = test_app.app.clone();
        let request_body = json!({
            "title": 42,
            "description": "Test description"
        });

        let request = Request::builder()
            .method("POST")
            .uri("/todos")
            .header("content-type", "application/json")
            .body(Body::from(request_body.to_string()))
            .expect("request should build");
        let response = app
            .oneshot(request)
            .await
            .expect("invalid request should still yield a response");

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let payload = body_json(response).await;
        let message = payload["message"]
            .as_str()
            .expect("message should be a string");
        assert!(message.contains("title"));
        assert_eq!(payload["code"], 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn cors_headers_are_exposed() {
        let _guard = test_lock().lock().await;
        let test_app = setup_app().await;
        let app = test_app.app.clone();

        let request = Request::builder()
            .method("OPTIONS")
            .uri("/todos")
            .header(header::ORIGIN, "https://example.com")
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
            .body(Body::empty())
            .expect("request should build");
        let response = app
            .oneshot(request)
            .await
            .expect("cors preflight should succeed");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .expect("allow-origin header should exist"),
            "*"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn gzip_compression_is_applied() {
        let _guard = test_lock().lock().await;
        let test_app = setup_app().await;
        let app = test_app.app.clone();

        let request = Request::builder()
            .uri("/openapi.json")
            .header(header::ACCEPT_ENCODING, "gzip")
            .body(Body::empty())
            .expect("request should build");
        let response = app
            .oneshot(request)
            .await
            .expect("compressed request should succeed");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get(header::CONTENT_ENCODING)
                .expect("content-encoding should exist"),
            "gzip"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn request_timeout_returns_408() {
        let _guard = test_lock().lock().await;
        let test_app = setup_app_with_timeout(TIMEOUT_TEST_REQUEST_TIMEOUT_MILLIS).await;
        let app = test_app.app.clone();

        let request = Request::builder()
            .uri("/health/slow")
            .body(Body::empty())
            .expect("request should build");
        let response = app
            .oneshot(request)
            .await
            .expect("timeout request should produce response");

        assert_eq!(response.status(), StatusCode::REQUEST_TIMEOUT);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn smoke_test_over_tcp_with_reqwest() {
        let _guard = test_lock().lock().await;
        let test_app = setup_app().await;
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener should bind");
        let address = listener.local_addr().expect("listener should expose address");
        let server = tokio::spawn(async move {
            serve(listener, test_app.app)
                .await
                .expect("server should run");
        });
        let client = Client::builder()
            .build()
            .expect("reqwest client should build");
        let base_url = format!("http://{address}");

        let health = client
            .get(format!("{base_url}/health"))
            .header("user-agent", "template-smoke-test")
            .send()
            .await
            .expect("health request should succeed");
        assert_eq!(health.status(), reqwest::StatusCode::OK);
        let health_body: serde_json::Value = health
            .json()
            .await
            .expect("health response should deserialize");
        assert_eq!(health_body["status"], "ok");
        assert_eq!(health_body["user_agent"], "template-smoke-test");

        let docs = client
            .get(format!("{base_url}/openapi.json"))
            .send()
            .await
            .expect("openapi request should succeed");
        assert_eq!(docs.status(), reqwest::StatusCode::OK);

        let scalar = client
            .get(format!("{base_url}/docs"))
            .send()
            .await
            .expect("docs page request should succeed");
        assert_eq!(scalar.status(), reqwest::StatusCode::OK);

        server.abort();
        let _ = server.await;
    }
}
