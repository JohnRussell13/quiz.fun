use postgres::Row;

use crate::routes::challenge::types::Answer;

pub fn extract_answers(rows: Vec<Row>) -> Result<Vec<Answer>, String> {
    rows.into_iter()
        .map(|row| {
            row.try_get::<_, Answer>(0)
                .map_err(|e| format!("Failed to parse answer: {}", e))
        })
        .collect()
}
