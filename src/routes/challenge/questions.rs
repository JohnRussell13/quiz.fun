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

    let rows = match client.query(query, &[&key]).await {
        Ok(rows) if !rows.is_empty() => rows,
        Ok(_) => return (StatusCode::NOT_FOUND, "Nothing found").into_response(),
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("DB error: {}", e),
            )
                .into_response()
        }
    };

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

    let res = QuestionList { list: results };
    Json(res).into_response()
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
        .execute(query, &[&payload.user_a, &payload.user_b, &payload.prize])
        .await;

    return (StatusCode::OK, "Challenge crated").into_response();
}

pub async fn get_user_a_challenges(
    key: String,
    db_client: Arc<Mutex<Client>>,
) -> impl IntoResponse {
    let client = db_client.lock().await;

    let query = "
        SELECT id, user_b, prize FROM challenges WHERE user_a = $1 AND played_a = false
    ";

    let rows = match client.query(query, &[&key]).await {
        Ok(rows) if !rows.is_empty() => rows,
        Ok(_) => return (StatusCode::NOT_FOUND, "Nothing found").into_response(),
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("DB error: {}", e),
            )
                .into_response()
        }
    };

    let results: Vec<ChallengeAInfo> = rows
        .into_iter()
        .map(|row| ChallengeAInfo {
            id: row.get(0),
            user_b: row.get(1),
            prize: row.get(2),
        })
        .collect();

    let res = MyChallenges { list: results };
    Json(res).into_response()
}

pub async fn get_user_b_challenges(
    key: String,
    db_client: Arc<Mutex<Client>>,
) -> impl IntoResponse {
    let client = db_client.lock().await;

    let query = "
        SELECT id, user_a, prize FROM challenges WHERE user_b = $1 AND played_b = false
    ";

    let rows = match client.query(query, &[&key]).await {
        Ok(rows) if !rows.is_empty() => rows,
        Ok(_) => return (StatusCode::NOT_FOUND, "Nothing found").into_response(),
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("DB error: {}", e),
            )
                .into_response()
        }
    };

    let results: Vec<ChallengeBInfo> = rows
        .into_iter()
        .map(|row| ChallengeBInfo {
            id: row.get(0),
            user_a: row.get(1),
            prize: row.get(2),
        })
        .collect();

    let res = OtherChallenges { list: results };
    Json(res).into_response()
}

pub async fn post_answers(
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
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("DB error: {}", e),
            )
                .into_response()
        }
    };

    let results = match extract_answers(rows) {
        Ok(answers) => answers,
        Err(e) => return (StatusCode::BAD_REQUEST, e).into_response(),
    };

    let score = results
        .iter()
        .zip(payload.answers.iter())
        .filter(|(res, ans)| res == ans)
        .count() as i32;

    let query = "
        SELECT user_a, user_b, played_a, played_b
        FROM challenges
        WHERE id = $1;
    ";
    let rows = match client.query(query, &[&payload.challenge]).await {
        Ok(rows) if !rows.is_empty() => rows,
        Ok(_) => return (StatusCode::NOT_FOUND, "Nothing found").into_response(),
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("DB error: {}", e),
            )
                .into_response()
        }
    };

    let row = rows.get(0).unwrap();
    let results = CheckUser {
        user_a: row.get(0),
        user_b: row.get(1),
        played_a: row.get(2),
        played_b: row.get(3),
    };

    let query = if payload.user == results.user_a {
        if results.played_a {
            return (StatusCode::BAD_REQUEST, "Already played").into_response();
        } else {
            "UPDATE challenges SET played_a = true, score_a = $1 WHERE id = $2"
        }
    } else if payload.user == results.user_b {
        if results.played_b {
            return (StatusCode::BAD_REQUEST, "Already played").into_response();
        } else {
            "UPDATE challenges SET played_b = true, score_b = $1 WHERE id = $2"
        }
    } else {
        return (StatusCode::BAD_REQUEST, "Wrong player").into_response();
    };

    match client.execute(query, &[&score, &payload.challenge]).await {
        Ok(_) => return (StatusCode::OK, "Answers added").into_response(),
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("DB error: {}", e),
            )
                .into_response()
        }
    };
}
