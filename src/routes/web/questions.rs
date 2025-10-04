use axum::{http::StatusCode, response::IntoResponse, Json};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_postgres::Client;

use super::types::*;

pub async fn get_all(db_client: Arc<Mutex<Client>>) -> impl IntoResponse {
    let client = db_client.lock().await;

    let query = "SELECT * FROM questions";
    let rows = client.query(query, &[]).await;

    match rows {
        Ok(rows) if !rows.is_empty() => {
            let results: Vec<Question> = rows
                .into_iter()
                .map(|row| Question {
                    questionid: row.get(0),
                    question: row.get(1),
                    answera: row.get(2),
                    answerb: row.get(3),
                    answerc: row.get(4),
                    answerd: row.get(5),
                })
                .collect();

            let host_data = QuestionList { list: results };
            Json(host_data).into_response()
        }
        _ => (StatusCode::NOT_FOUND, format!("Nothing found")).into_response(),
    }
}
