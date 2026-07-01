mod error;
mod models;
mod storage;
mod handlers;

use axum::{
    routing::{get, post, put, delete},
    Router,
};

use handlers::{
    create_task_handler, get_task_handler, list_task_handler, update_task_handler, delete_task_handler
};

use storage::create_storage;
use tower_http::{
    trace::TraceLayer,
    cors::CorsLayer,
};

use tracing_subscriber::{ layer::SubscriberExt, util::SubscriberInitExt};


fn init_tracing(){
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "task_api=debug, tower_http=debug".into()))
            .with(tracing_subscriber::fmt::layer())
            .init();
}

#[tokio::main]
async fn main() {
    init_tracing();

    let storage = create_storage();

    let app = Router::new()
        .route("/", post(create_task_handler))
        .route("/tasks", get(list_task_handler))
        .route("/tasks/{id}", get(get_task_handler))
        .route("/tasks/{id}", put(update_task_handler))
        .route("/tasks/{id}", delete(delete_task_handler))
        .layer(CorsLayer::permissive())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(
                    |request: &axum::http::Request<_>|
                    tracing::span!(
                        tracing::Level::INFO,
                        "request",
                        method = %request.method(),
                        uri = %request.uri()
                    )
                )
            
        )
        .with_state(storage);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("Server running on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}
