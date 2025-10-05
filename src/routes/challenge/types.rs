use postgres::types::{FromSql, Type};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::str;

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

#[derive(Serialize, Deserialize, PartialEq)]
pub enum Answer {
    A,
    B,
    C,
    D,
}

impl<'a> FromSql<'a> for Answer {
    fn from_sql(_ty: &Type, raw: &'a [u8]) -> Result<Self, Box<dyn Error + Sync + Send>> {
        let s = str::from_utf8(raw)?;
        match s {
            "A" => Ok(Answer::A),
            "B" => Ok(Answer::B),
            "C" => Ok(Answer::C),
            "D" => Ok(Answer::D),
            other => {
                // wrap in a proper error type
                Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("Invalid answer: {}", other),
                )))
            }
        }
    }

    fn accepts(ty: &Type) -> bool {
        ty.name() == "answer"
    }
}

#[derive(Serialize, Deserialize, PartialEq)]
pub struct ChallengeAnswers {
    pub answers: Vec<Answer>,
    pub user: String,
    pub challenge: i32,
}

#[derive(Serialize, PartialEq)]
pub struct CheckUser {
    pub user_a: String,
    pub user_b: String,
    pub played_a: bool,
    pub played_b: bool,
}

#[derive(Serialize, Deserialize, PartialEq)]
pub struct ChallengeAInfo {
    pub id: i32,
    pub user_b: String,
    pub prize: i32,
}

#[derive(Serialize, Deserialize, PartialEq)]
pub struct MyChallenges {
    pub list: Vec<ChallengeAInfo>,
}

#[derive(Serialize, Deserialize, PartialEq)]
pub struct ChallengeBInfo {
    pub id: i32,
    pub user_a: String,
    pub prize: i32,
}

#[derive(Serialize, Deserialize, PartialEq)]
pub struct OtherChallenges {
    pub list: Vec<ChallengeBInfo>,
}
