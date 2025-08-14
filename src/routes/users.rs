use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;
use crate::auth::AuthUser;
use crate::models::user::{User, UserProfile, UserWithProfile, UpdateUserRequest, UpdateProfileRequest};
use tracing::{error, info};

/// Get current user profile
pub async fn get_current_user(
    auth_user: AuthUser,
    State(pool): State<PgPool>,
) -> impl IntoResponse {
    let user_id = auth_user.0.id;
    
    match get_user_with_profile(&pool, user_id).await {
        Ok(user_with_profile) => Json(user_with_profile).into_response(),
        Err(err) => {
            error!("Failed to get user profile: {}", err);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Get user by ID (admin or self only)
pub async fn get_user_by_id(
    auth_user: AuthUser,
    Path(user_id): Path<Uuid>,
    State(pool): State<PgPool>,
) -> impl IntoResponse {
    // Check if user is accessing their own profile
    if auth_user.0.id != user_id {
        // Could add admin check here
        return StatusCode::FORBIDDEN.into_response();
    }
    
    match get_user_with_profile(&pool, user_id).await {
        Ok(user_with_profile) => Json(user_with_profile).into_response(),
        Err(err) => {
            error!("Failed to get user profile: {}", err);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Update current user
pub async fn update_current_user(
    auth_user: AuthUser,
    State(pool): State<PgPool>,
    Json(update_request): Json<UpdateUserRequest>,
) -> impl IntoResponse {
    let user_id = auth_user.0.id;
    
    let mut query_builder = sqlx::QueryBuilder::new("UPDATE users SET updated_at = NOW()");
    let mut has_updates = false;
    
    if let Some(username) = &update_request.username {
        if has_updates {
            query_builder.push(", username = ");
        } else {
            query_builder.push(", username = ");
        }
        query_builder.push_bind(username);
        has_updates = true;
    }
    
    if let Some(email) = &update_request.email {
        if has_updates {
            query_builder.push(", email = ");
        } else {
            query_builder.push(", email = ");
        }
        query_builder.push_bind(email);
        has_updates = true;
    }
    
    if let Some(first_name) = &update_request.first_name {
        if has_updates {
            query_builder.push(", first_name = ");
        } else {
            query_builder.push(", first_name = ");
        }
        query_builder.push_bind(first_name);
        has_updates = true;
    }
    
    if let Some(last_name) = &update_request.last_name {
        if has_updates {
            query_builder.push(", last_name = ");
        } else {
            query_builder.push(", last_name = ");
        }
        query_builder.push_bind(last_name);
        has_updates = true;
    }
    
    if let Some(phone) = &update_request.phone {
        if has_updates {
            query_builder.push(", phone = ");
        } else {
            query_builder.push(", phone = ");
        }
        query_builder.push_bind(phone);
        has_updates = true;
    }
    
    if let Some(profile_picture) = &update_request.profile_picture {
        if has_updates {
            query_builder.push(", profile_picture = ");
        } else {
            query_builder.push(", profile_picture = ");
        }
        query_builder.push_bind(profile_picture);
        has_updates = true;
    }
    
    if let Some(preferences) = &update_request.preferences {
        if has_updates {
            query_builder.push(", preferences = ");
        } else {
            query_builder.push(", preferences = ");
        }
        query_builder.push_bind(preferences);
        has_updates = true;
    }
    
    if !has_updates {
        return StatusCode::BAD_REQUEST.into_response();
    }
    
    query_builder.push(" WHERE id = ");
    query_builder.push_bind(user_id);
    query_builder.push(" RETURNING *");
    
    let query = query_builder.build_query_as::<User>();
    
    match query.fetch_one(&pool).await {
        Ok(updated_user) => {
            info!("User {} updated successfully", user_id);
            Json(updated_user).into_response()
        }
        Err(err) => {
            error!("Failed to update user: {}", err);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Create or update user profile
pub async fn update_user_profile(
    auth_user: AuthUser,
    State(pool): State<PgPool>,
    Json(profile_request): Json<UpdateProfileRequest>,
) -> impl IntoResponse {
    let user_id = auth_user.0.id;
    
    // Check if profile exists
    let existing_profile = sqlx::query!(
        "SELECT id FROM user_profiles WHERE user_id = $1",
        user_id
    )
    .fetch_optional(&pool)
    .await;
    
    let result = match existing_profile {
        Ok(Some(_)) => {
            // Update existing profile
            update_existing_profile(&pool, user_id, profile_request).await
        }
        Ok(None) => {
            // Create new profile
            create_new_profile(&pool, user_id, profile_request).await
        }
        Err(err) => {
            error!("Failed to check existing profile: {}", err);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    
    match result {
        Ok(profile) => {
            info!("Profile updated for user {}", user_id);
            Json(profile).into_response()
        }
        Err(err) => {
            error!("Failed to update profile: {}", err);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Delete current user account
pub async fn delete_current_user(
    auth_user: AuthUser,
    State(pool): State<PgPool>,
) -> impl IntoResponse {
    let user_id = auth_user.0.id;
    
    // Start transaction
    let mut tx = match pool.begin().await {
        Ok(tx) => tx,
        Err(err) => {
            error!("Failed to start transaction: {}", err);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    
    // Delete user (cascades to profile and sessions)
    let result = sqlx::query!(
        "DELETE FROM users WHERE id = $1",
        user_id
    )
    .execute(&mut *tx)
    .await;
    
    match result {
        Ok(_) => {
            if let Err(err) = tx.commit().await {
                error!("Failed to commit transaction: {}", err);
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
            info!("User {} deleted successfully", user_id);
            StatusCode::NO_CONTENT.into_response()
        }
        Err(err) => {
            let _ = tx.rollback().await;
            error!("Failed to delete user: {}", err);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

// Helper functions

async fn get_user_with_profile(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<UserWithProfile, sqlx::Error> {
    let user = sqlx::query_as!(
        User,
        r#"SELECT id, auth0_id, username, email, profile_picture, first_name, last_name, phone, preferences, subscription_tier, last_login, created_at, updated_at FROM users WHERE id = $1"#,
        user_id
    )
    .fetch_one(pool)
    .await?;
    
    let profile = sqlx::query_as!(
        UserProfile,
        "SELECT * FROM user_profiles WHERE user_id = $1",
        user_id
    )
    .fetch_optional(pool)
    .await?;
    
    Ok(UserWithProfile { user, profile })
}

async fn create_new_profile(
    pool: &PgPool,
    user_id: Uuid,
    profile_request: UpdateProfileRequest,
) -> Result<UserProfile, sqlx::Error> {
    let profile_id = Uuid::new_v4();
    let now = chrono::Utc::now().naive_utc();
    
    sqlx::query_as!(
        UserProfile,
        r#"
        INSERT INTO user_profiles (
            id, user_id, bio, location, timezone, language, currency,
            notification_preferences, privacy_settings, created_at, updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING *
        "#,
        profile_id,
        user_id,
        profile_request.bio,
        profile_request.location,
        profile_request.timezone,
        profile_request.language,
        profile_request.currency,
        profile_request.notification_preferences,
        profile_request.privacy_settings,
        now,
        now
    )
    .fetch_one(pool)
    .await
}

async fn update_existing_profile(
    pool: &PgPool,
    user_id: Uuid,
    profile_request: UpdateProfileRequest,
) -> Result<UserProfile, sqlx::Error> {
    sqlx::query_as!(
        UserProfile,
        r#"
        UPDATE user_profiles SET
            bio = COALESCE($2, bio),
            location = COALESCE($3, location),
            timezone = COALESCE($4, timezone),
            language = COALESCE($5, language),
            currency = COALESCE($6, currency),
            notification_preferences = COALESCE($7, notification_preferences),
            privacy_settings = COALESCE($8, privacy_settings),
            updated_at = NOW()
        WHERE user_id = $1
        RETURNING *
        "#,
        user_id,
        profile_request.bio,
        profile_request.location,
        profile_request.timezone,
        profile_request.language,
        profile_request.currency,
        profile_request.notification_preferences,
        profile_request.privacy_settings
    )
    .fetch_one(pool)
    .await
}

/// Create user routes
pub fn user_routes() -> axum::Router<PgPool> {
    axum::Router::new()
        .route("/me", axum::routing::get(get_current_user))
        .route("/me", axum::routing::put(update_current_user))
        .route("/me", axum::routing::delete(delete_current_user))
        .route("/me/profile", axum::routing::put(update_user_profile))
        .route("/:id", axum::routing::get(get_user_by_id))
}
