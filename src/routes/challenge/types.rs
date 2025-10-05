use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct QuestionList {
    pub list: Vec<Question>,
}

#[derive(Serialize)]
pub struct Question {
    pub question: String,
    pub answer_a: String,
    pub answer_b: String,
    pub answer_c: String,
    pub answer_d: String,
}

#[derive(Serialize, Deserialize)]
pub struct ChallengeData {
    pub user_a: String,
    pub user_b: String,
    pub prize: i32,
}

#[derive(Serialize, Deserialize)]
pub enum Answer {
    A,
    B,
    C,
    D,
}

#[derive(Serialize, Deserialize)]
pub struct ChallengeAnswers {
    pub answers: Vec<Answer>,
    pub user: String,
}
