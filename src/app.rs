use axum::Router;
use std::env;
use tower_http::trace::TraceLayer;
use crate::routes;


pub async fn run_server() {
    let app = Router::new() 
        .merge(routes::root::routes())
        .layer(TraceLayer::new_for_http());

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("127.0.0.1:{}", port);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();

    println!("Server running on http://{}", &addr);
    tracing::info!("App started");

    axum::serve(listener, app).await.unwrap();
}