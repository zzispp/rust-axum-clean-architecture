#[cfg(test)]
mod test_observability {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::util::ServiceExt;

    use crate::domain::models::service_context::ServiceContext;
    use crate::tests::api::support::{body_json, body_string, setup_app, test_lock};

    #[tokio::test(flavor = "multi_thread")]
    async fn metrics_route_stays_available_during_maintenance() {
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

        let metrics_response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/metrics")
                    .body(Body::empty())
                    .expect("metrics request should build"),
            )
            .await
            .expect("metrics request should succeed");
        assert_eq!(metrics_response.status(), StatusCode::OK);

        let todos_response = app
            .oneshot(
                Request::builder()
                    .uri("/todos")
                    .body(Body::empty())
                    .expect("todos request should build"),
            )
            .await
            .expect("todos request should succeed");
        assert_eq!(todos_response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn metrics_expose_http_and_db_series_without_openapi_entry() {
        let _guard = test_lock().lock().await;
        let test_app = setup_app().await;
        let app = test_app.app.clone();

        let create_response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/todos")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "title": "metrics todo",
                            "description": "Metrics coverage"
                        })
                        .to_string(),
                    ))
                    .expect("create request should build"),
            )
            .await
            .expect("create request should succeed");
        assert_eq!(create_response.status(), StatusCode::CREATED);

        let openapi_response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/openapi.json")
                    .body(Body::empty())
                    .expect("openapi request should build"),
            )
            .await
            .expect("openapi request should succeed");
        let openapi = body_json(openapi_response).await;
        assert!(openapi["paths"].get("/metrics").is_none());

        let metrics_response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/metrics")
                    .body(Body::empty())
                    .expect("metrics request should build"),
            )
            .await
            .expect("metrics request should succeed");
        assert_eq!(metrics_response.status(), StatusCode::OK);
        let metrics = body_string(metrics_response).await;

        assert!(metrics.contains("http_requests_total"));
        assert!(metrics.contains("http_request_duration_seconds_bucket"));
        assert!(metrics.contains("http_requests_in_flight"));
        assert!(metrics.contains("db_queries_total"));
        assert!(metrics.contains("db_query_duration_seconds_bucket"));
        assert!(metrics.contains("route=\"/todos\""));
        assert!(!metrics.contains("route=\"/metrics\""));
    }
}
