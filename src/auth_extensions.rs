//! Auth extensions for different state types

use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
};

use crate::auth::{AuthUser, Claims};
use crate::models::user::User;
use crate::wallet::WalletState;

#[async_trait]
impl FromRequestParts<WalletState> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &WalletState) -> Result<Self, Self::Rejection> {
        // Extract the PgPool from WalletState
        let pool = &state.pool;
        
        // Get claims from request extensions (set by auth middleware)
        let claims = parts
            .extensions
            .get::<Claims>()
            .ok_or(StatusCode::UNAUTHORIZED)?
            .clone();

        // Look up user by Auth0 ID
        let user = sqlx::query_as!(
            User,
            r#"SELECT id, auth0_id, username, email, profile_picture, first_name, last_name, phone, preferences, subscription_tier, last_login, created_at, updated_at FROM users WHERE auth0_id = $1"#,
            claims.sub
        )
        .fetch_optional(pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        match user {
            Some(user) => Ok(AuthUser(user)),
            None => {
                // Create user if not exists
                let user_id = uuid::Uuid::new_v4();
                let now = chrono::Utc::now().naive_utc();
                
                let user = sqlx::query_as!(
                    User,
                    r#"
                    INSERT INTO users (id, auth0_id, username, email, created_at, updated_at)
                    VALUES ($1, $2, $3, $4, $5, $6)
                    RETURNING id, auth0_id, username, email, profile_picture, first_name, last_name, phone, preferences, subscription_tier, last_login, created_at, updated_at
                    "#,
                    user_id,
                    claims.sub,
                    claims.name.clone().unwrap_or_else(|| claims.email.clone().unwrap_or_else(|| "user".to_string())),
                    claims.email,
                    now,
                    now
                )
                .fetch_one(pool)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

                Ok(AuthUser(user))
            }
        }
    }
}
