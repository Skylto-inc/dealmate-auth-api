use axum::{routing::{get, post}, Router, Json};
use serde_json::{json, Value};
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .route("/users", get(get_users).post(create_user))
        .route("/users/:id", get(get_user))
        .route("/auth/login", post(login))
        .route("/auth/register", post(register))
        .route("/settings", get(get_settings).post(update_settings))
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    println!("🔐 User Service running on port 3001");
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> Json<Value> {
    Json(json!({"status": "healthy", "service": "user-service", "features": ["auth", "users", "settings"]}))
}

async fn get_users() -> Json<Value> {
    Json(json!({"users": [], "message": "User listing from User Service"}))
}

async fn create_user() -> Json<Value> {
    Json(json!({"message": "User created in User Service", "id": "user_123"}))
}

async fn get_user() -> Json<Value> {
    Json(json!({"user": {"id": "user_123", "name": "John Doe"}, "service": "user-service"}))
}

async fn login() -> Json<Value> {
    Json(json!({"token": "jwt_token_from_user_service", "message": "Login successful"}))
}

async fn register() -> Json<Value> {
    Json(json!({"message": "User registered via User Service", "id": "user_456"}))
}

async fn get_settings() -> Json<Value> {
    Json(json!({"settings": {"theme": "dark", "notifications": true}, "service": "user-service"}))
}

async fn update_settings() -> Json<Value> {
    Json(json!({"message": "Settings updated in User Service"}))
}
