use serde::Serialize;

// For data fetch
#[derive(Serialize)]
pub struct QuestionList {
    pub list: Vec<Question>,
}

// For database
#[derive(Serialize)]
pub struct Question {
    pub question: String,
    pub answer_a: String,
    pub answer_b: String,
    pub answer_c: String,
    pub answer_d: String,
}
