use serde::Serialize;

// For data fetch
#[derive(Serialize)]
pub struct QuestionList {
    pub list: Vec<Question>,
}

// For database
#[derive(Serialize)]
pub struct Question {
    pub questionid: i32,
    pub question: String,
    pub answera: String,
    pub answerb: String,
    pub answerc: String,
    pub answerd: String,
}
