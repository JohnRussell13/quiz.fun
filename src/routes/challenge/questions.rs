use axum::{http::StatusCode, response::IntoResponse, Json};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_postgres::Client;

use super::types::*;
use super::utils::*;

pub async fn get_questions(key: i32, db_client: Arc<Mutex<Client>>) -> impl IntoResponse {
    let client = db_client.lock().await;

    let query = "
        SELECT q.question, q.answer_a, q.answer_b, q.answer_c, q.answer_d
        FROM challenge_questions cq
        JOIN questions q ON cq.question_id = q.id
        WHERE cq.challenge_id = $1
        ORDER BY cq.position
    ";
    let rows = client.query(query, &[&key]).await;

    match rows {
        Ok(rows) if !rows.is_empty() => {
            let results: Vec<Question> = rows
                .into_iter()
                .map(|row| Question {
                    question: row.get(0),
                    answer_a: row.get(1),
                    answer_b: row.get(2),
                    answer_c: row.get(3),
                    answer_d: row.get(4),
                })
                .collect();

            let host_data = QuestionList { list: results };
            Json(host_data).into_response()
        }
        _ => (StatusCode::NOT_FOUND, format!("Nothing found")).into_response(),
    }
}

pub async fn create_challenge(
    payload: Json<ChallengeData>,
    db_client: Arc<Mutex<Client>>,
) -> impl IntoResponse {
    let client = db_client.lock().await;

    let query = "
        INSERT INTO challenges(user_a, user_b, prize, played_a, played_b, score_a, score_b) VALUES($1, $2, $3, false, false, 0, 0);
    ";
    let _ = client
        .query(query, &[&payload.user_a, &payload.user_b, &payload.prize])
        .await;

    return (StatusCode::OK, format!("Challenge crated")).into_response();
}

pub async fn send_answers(
    payload: Json<ChallengeAnswers>,
    db_client: Arc<Mutex<Client>>,
) -> impl IntoResponse {
    let client = db_client.lock().await;

    let query = "
        SELECT q.correct_answer
        FROM challenge_questions cq
        JOIN questions q ON cq.question_id = q.id
        WHERE cq.challenge_id = $1
        ORDER BY cq.position
    ";
    let rows = match client.query(query, &[&payload.challenge]).await {
        Ok(rows) if !rows.is_empty() => rows,
        Ok(_) => return (StatusCode::NOT_FOUND, "Nothing found").into_response(),
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB error").into_response(),
    };

    let results = match extract_answers(rows) {
        Ok(answers) => answers,
        Err(e) => return (StatusCode::BAD_REQUEST, e).into_response(),
    };

    let score = results
        .iter()
        .zip(payload.answers.iter())
        .filter(|(res, ans)| res == ans)
        .count();

    return (StatusCode::OK, format!("Answers added")).into_response();
}
