use axum::{
    Json, extract::Path, extract::Query, extract::State, http::StatusCode, response::IntoResponse,
};
use serde::Deserialize;

use crate::{core::app_state::AppState, model::PostRequest, service};

#[derive(Deserialize)]
pub struct SearchQuery {
    pub term: String,
}

// Create Post (POST)
pub async fn create_post_handler(
    State(state): State<AppState>,
    Json(payload): Json<PostRequest>,
) -> impl IntoResponse {
    match service::create_post(&state.db_pool, &payload).await {
        Ok(post) => (StatusCode::CREATED, Json(post)).into_response(),
        Err(e) => e.into_response(),
    }
}

// Update Post (PUT)
pub async fn update_post_handler(
    State(state): State<AppState>,
    Path(post_id): Path<i32>,
    Json(payload): Json<PostRequest>,
) -> impl IntoResponse {
    match service::update_post(&state.db_pool, post_id, &payload).await {
        Ok(post) => (StatusCode::OK, Json(post)).into_response(),
        Err(e) => e.into_response(),
    }
}

// Delete Post (DELETE)
pub async fn delete_post_handler(
    State(state): State<AppState>,
    Path(post_id): Path<i32>,
) -> impl IntoResponse {
    match service::delete_post(&state.db_pool, post_id).await {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => e.into_response(),
    }
}

// Fetch Single Post (GET id)
pub async fn fetch_one_post_handler(
    State(state): State<AppState>,
    Path(post_id): Path<i32>,
) -> impl IntoResponse {
    match service::get_post(&state.db_pool, post_id).await {
        Ok(post) => (StatusCode::OK, Json(post)).into_response(),
        Err(e) => e.into_response(),
    }
}

// Fetch All Posts (GET all)
pub async fn fetch_all_posts_handler(State(state): State<AppState>) -> impl IntoResponse {
    match service::get_all_posts(&state.db_pool).await {
        Ok(posts) => (StatusCode::OK, Json(posts)).into_response(),
        Err(e) => e.into_response(),
    }
}

// Filter Posts by search term
pub async fn search_posts_handler(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> impl IntoResponse {
    match service::search_posts(&state.db_pool, &query.term).await {
        Ok(posts) => (StatusCode::OK, Json(posts)).into_response(),
        Err(e) => e.into_response(),
    }
}
