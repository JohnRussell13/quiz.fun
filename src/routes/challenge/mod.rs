use axum::{
    extract::Path,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_postgres::Client;

use crate::routes::challenge::types::{ChallengeAnswers, ChallengeData};

pub mod questions;
pub mod types;
pub mod utils;

pub fn routes(db_client: Arc<Mutex<Client>>) -> Router {
    let question_client = db_client.clone();
    let challenge_client = db_client.clone();
    let answers_client = db_client.clone();

    Router::new()
        .route(
            "/:key",
            get(move |Path(key): Path<i32>| questions::get_questions(key, question_client.clone())),
        )
        .route(
            "/new",
            post({
                move |payload: Json<ChallengeData>| {
                    questions::create_challenge(payload, challenge_client.clone())
                }
            }),
        )
        .route(
            "/answers",
            post({
                move |payload: Json<ChallengeAnswers>| {
                    questions::send_answers(payload, answers_client.clone())
                }
            }),
        )
}
