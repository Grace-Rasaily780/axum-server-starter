mod app;
use dotenvy::dotenv;
use tracing::{Level};
use tracing_subscriber::{EnvFilter};
use tracing_appender::rolling::daily;
mod routes;

fn init_logger() {
    // Setup file logger
    let file_appender = daily("logs", "app.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    // Prevent the guard from being dropped
    Box::leak(Box::new(guard));

    // Setup subscriber
    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_env_filter(EnvFilter::from_default_env()) // uses RUST_LOG
        .with_max_level(Level::DEBUG) // optional if not using .env
        .init();
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    init_logger();

    app::run_server().await;
}