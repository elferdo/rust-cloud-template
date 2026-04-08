use axum::{Json, Router, routing::get};
use error_stack::{Report, ResultExt};
use serde_json::{Value, json};
use thiserror::Error;
use tracing::instrument;

#[derive(Debug, Error)]
enum AppError {
    #[error("running axum server")]
    AxumServeError,

    #[error("listening on tcp address")]
    TcpListenError,
}

#[instrument(ret(Debug))]
async fn success_handler() -> Result<Json<Value>, ()> {
    let message = json!({"result": "ok"});

    let response = Json::from(message);

    Ok(response)
}

#[instrument(err(Debug))]
async fn error_handler() -> Result<(), Json<Value>> {
    let message = json!({"result": "err"});

    let response = Json::from(message);

    Err(response)
}

#[tokio::main]
async fn main() -> Result<(), Report<AppError>> {
    tracing_subscriber::fmt().pretty().init();

    let app = Router::new()
        .route("/success", get(success_handler))
        .route("/error", get(error_handler));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .change_context(AppError::TcpListenError)?;

    axum::serve(listener, app)
        .await
        .change_context(AppError::AxumServeError)?;

    Ok(())
}
