use axum::{response::Response, middleware::Next};
use axum::http::Request;
use axum::body::Body;
use uuid::Uuid;

tokio::task_local! {
    static REQ_TRACE_ID: String;
}

pub fn current_trace_id() -> Option<String> {
    REQ_TRACE_ID.try_with(|v| v.clone()).ok()
}

pub async fn set_trace_id(req: Request<Body>, next: Next) -> Response {
    let trace = Uuid::new_v4().to_string();
    // Run the remainder of the request within a task-local scope that carries the trace id
    REQ_TRACE_ID.scope(trace, async move { next.run(req).await }).await
}
