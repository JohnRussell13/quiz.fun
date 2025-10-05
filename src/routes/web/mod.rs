use axum::{extract::Path, routing::get, Router};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_postgres::Client;

pub mod questions;
pub mod types;

pub fn routes(db_client: Arc<Mutex<Client>>) -> Router {
    let question_client = db_client.clone();

    Router::new().route(
        "/challenge/:key",
        get(move |Path(key): Path<i32>| questions::get_questions(key, question_client.clone())),
    )
}
