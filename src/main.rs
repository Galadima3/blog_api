use anyhow::{Context, Ok};
use axum::{
    Router,
    routing::{delete, get, post, put},
};
use dotenvy::dotenv;

use crate::{
    core::{app_state::AppState, config::Config, db::init_db},
    handler::{
        create_post_handler, delete_post_handler, fetch_all_posts_handler, fetch_one_post_handler,
        search_posts_handler, update_post_handler,
    },
};

mod core;
mod handler;
mod model;
mod repository;
mod service;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();
    let config = Config::from_env().context("Failed to load Config file")?;
    let pool = init_db(&config.database_url).await?;

    let state = AppState { db_pool: pool };
    let bind_addr = format!("{}:{}", config.host, config.port);

    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    let app = build_app(state);

    axum::serve(listener, app).await?;
    Ok(())
}

fn build_app(state: AppState) -> Router {
    let post_routes = Router::new()
        .route("/", post(create_post_handler))
        .route("/", get(fetch_all_posts_handler))
        .route("/search", get(search_posts_handler))
        .route("/{id}", get(fetch_one_post_handler))
        .route("/{id}", put(update_post_handler))
        .route("/{id}", delete(delete_post_handler));

    Router::new()
        .route("/", get(|| async { "Hello World" }))
        .nest("/posts", post_routes)
        .with_state(state)
}
