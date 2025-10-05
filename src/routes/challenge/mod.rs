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
    let get_questions_client = db_client.clone();
    let get_user_a_challenges_client = db_client.clone();
    let get_user_b_challenges_client = db_client.clone();
    let create_challenge_client = db_client.clone();
    let post_answers_client = db_client.clone();

    Router::new()
        .route(
            "/:key",
            get(move |Path(key): Path<i32>| {
                questions::get_questions(key, get_questions_client.clone())
            }),
        )
        .route(
            "/mine/:key",
            get(move |Path(key): Path<String>| {
                questions::get_user_a_challenges(key, get_user_a_challenges_client.clone())
            }),
        )
        .route(
            "/others/:key",
            get(move |Path(key): Path<String>| {
                questions::get_user_b_challenges(key, get_user_b_challenges_client.clone())
            }),
        )
        .route(
            "/new",
            post({
                move |payload: Json<ChallengeData>| {
                    questions::create_challenge(payload, create_challenge_client.clone())
                }
            }),
        )
        .route(
            "/answers",
            post({
                move |payload: Json<ChallengeAnswers>| {
                    questions::post_answers(payload, post_answers_client.clone())
                }
            }),
        )
}
