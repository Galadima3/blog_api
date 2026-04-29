use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Deserialize)]
pub struct PostRequest {
    pub title: String,
    pub content: String,
    pub category: String,
    pub tags: Vec<String>
}

#[derive(Debug, FromRow, Serialize)]
pub struct PostResult {
    id: i32, 
    title: String,
    content: String,
    category: String,
    tags: Vec<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>
    
}

