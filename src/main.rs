use axum::Router;
use error_stack::{Report, ResultExt};
use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("running axum server")]
    AxumServeError,

    #[error("listening on tcp address")]
    TcpListenError,
}

#[tokio::main]
async fn main() -> Result<(), Report<AppError>> {
    let app = Router::new();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .change_context(AppError::TcpListenError)?;

    axum::serve(listener, app)
        .await
        .change_context(AppError::AxumServeError)?;

    Ok(())
}
