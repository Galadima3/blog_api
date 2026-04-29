// service.rs

use sqlx::PgPool;

use crate::{
    core::error::AppError,
    model::{PostRequest, PostResult},
    repository::{create, delete, find_by_id, list_all, search, update},
};

// Create
pub async fn create_post(pool: &PgPool, req: &PostRequest) -> Result<PostResult, AppError> {
    if req.title.trim().is_empty() {
        return Err(AppError::Validation("Title cannot be empty".to_string()));
    }
    if req.content.trim().is_empty() {
        return Err(AppError::Validation("Content cannot be empty".to_string()));
    }

    create(pool, req).await.map_err(AppError::Internal)
}

// Read
pub async fn get_post(pool: &PgPool, id: i32) -> Result<PostResult, AppError> {
    find_by_id(pool, id)
        .await
        .map_err(AppError::Internal)?
        .ok_or(AppError::NotFound) // None → 404
}

pub async fn get_all_posts(pool: &PgPool) -> Result<Vec<PostResult>, AppError> {
    list_all(pool).await.map_err(AppError::Internal)
}

pub async fn search_posts(pool: &PgPool, term: &str) -> Result<Vec<PostResult>, AppError> {
    if term.trim().is_empty() {
        return Err(AppError::Validation(
            "Search term cannot be empty".to_string(),
        ));
    }

    search(pool, term).await.map_err(AppError::Internal)
}

// Update
pub async fn update_post(
    pool: &PgPool,
    id: i32,
    req: &PostRequest,
) -> Result<PostResult, AppError> {
    if req.title.trim().is_empty() {
        return Err(AppError::Validation("Title cannot be empty".to_string()));
    }
    if req.content.trim().is_empty() {
        return Err(AppError::Validation("Content cannot be empty".to_string()));
    }

    update(pool, id, req)
        .await
        .map_err(AppError::Internal)?
        .ok_or(AppError::NotFound) // None → 404
}

// Delete
pub async fn delete_post(pool: &PgPool, id: i32) -> Result<(), AppError> {
    let deleted = delete(pool, id).await.map_err(AppError::Internal)?;

    if !deleted {
        return Err(AppError::NotFound); // false → 404
    }

    Ok(())
}
