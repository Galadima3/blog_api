use sqlx::PgPool;

use crate::model::{PostRequest, PostResult};

// Create Post (POST)
pub async fn create(pool: &PgPool, req: &PostRequest) -> anyhow::Result<PostResult> {
    let post = sqlx::query_as::<_, PostResult>(
        r#"
        INSERT INTO posts (title, content, category, tags)
        VALUES ($1, $2, $3, $4)
        RETURNING *
        "#,
    )
    .bind(&req.title)
    .bind(&req.content)
    .bind(&req.category)
    .bind(&req.tags as &[String])
    .fetch_one(pool)
    .await?;

    Ok(post)
}

// Fetch Single Post (GET id)
pub async fn find_by_id(pool: &PgPool, id: i32) -> anyhow::Result<Option<PostResult>> {
    let post = sqlx::query_as::<_, PostResult>("SELECT * FROM posts WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;

    Ok(post)
}

// Fetch All Posts (GET all)
pub async fn list_all(pool: &PgPool) -> anyhow::Result<Vec<PostResult>> {
    let posts = sqlx::query_as::<_, PostResult>("SELECT * FROM posts ORDER BY created_at DESC")
        .fetch_all(pool)
        .await?;

    Ok(posts)
}

// Update Post (PUT)
pub async fn update(
    pool: &PgPool,
    id: i32,
    req: &PostRequest,
) -> anyhow::Result<Option<PostResult>> {
    let post = sqlx::query_as::<_, PostResult>(
        r#"
        UPDATE posts
        SET title = $1, content = $2, category = $3, tags = $4
        WHERE id = $5
        RETURNING *
        "#,
    )
    .bind(&req.title)
    .bind(&req.content)
    .bind(&req.category)
    .bind(&req.tags as &[String])
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(post)
}

// Delete Post (DELETE)
pub async fn delete(pool: &PgPool, id: i32) -> anyhow::Result<bool> {
    let result = sqlx::query("DELETE FROM posts WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() > 0)
}

// Filter Posts by search term
pub async fn search(pool: &PgPool, term: &str) -> anyhow::Result<Vec<PostResult>> {
    let posts = sqlx::query_as::<_, PostResult>(
        r#"
        SELECT * FROM posts
        WHERE
            title    ILIKE $1 OR
            content  ILIKE $1 OR
            category ILIKE $1 OR
            $1 = ANY(tags)
        ORDER BY created_at DESC
        "#,
    )
    .bind(format!("%{}", term))
    .fetch_all(pool)
    .await?;

    Ok(posts)
}
