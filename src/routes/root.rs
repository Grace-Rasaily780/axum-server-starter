use axum::{Router, routing::get};


pub fn routes() -> Router {
    Router::new()
        .route("/", get(hello))
}

async fn hello() -> &'static str {
    "Hello, World"
}

