use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use tokio::signal;
use tracing::{Level, debug, info, warn};
use uuid::Uuid;

const APP_NAME: &str = env!("CARGO_PKG_NAME");
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize)]
struct RootResult {
    name: String,
    version: String,
}

#[derive(Serialize)]
struct User {
    id: Uuid,
    username: String,
}

#[derive(Deserialize)]
struct CreateUser {
    username: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .compact()
        .with_max_level(Level::DEBUG)
        .init();

    run_server().await.unwrap();
    info!("Goodbye!");
    Ok(())
}

#[tracing::instrument(name = "app", fields(name = APP_NAME, version = APP_VERSION))]
async fn run_server() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new()
        .route("/", get(root))
        .route("/users", post(create_user));

    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();

    info!("App starting and serve localhost:3000");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await
            .expect("failed to handle SIGTERM signal");
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            info!("Received Ctrl+C signal");
        },
        _ = terminate => {
            info!("Received SIGTERM signal");
        },
    }
}

async fn root() -> (StatusCode, Json<RootResult>) {
    debug!("Root request received");
    (
        StatusCode::OK,
        Json(RootResult {
            name: APP_NAME.to_string(),
            version: APP_VERSION.to_string(),
        }),
    )
}

#[tracing::instrument(name = "create_user_handler", skip_all, fields(user = %payload.username))]
async fn create_user(Json(payload): Json<CreateUser>) -> (StatusCode, Json<User>) {
    debug!("Create user request received");

    if payload.username.is_empty() {
        warn!("Failed create user: username is empty");
        return (
            StatusCode::BAD_REQUEST,
            Json(User {
                id: Uuid::default(),
                username: payload.username,
            }),
        );
    }

    let created_user = User {
        id: Uuid::new_v4(),
        username: payload.username,
    };

    info!(user_id = %created_user.id, "User successfully created");
    (StatusCode::CREATED, Json(created_user))
}
