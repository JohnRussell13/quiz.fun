use axum::Router;

use crate::database;

mod challenge;

pub async fn create() -> Router {
    let db_client = database::psqldb::connect().await;
    println!("Connected to the database!");

    Router::new().nest("/challenge", challenge::routes(db_client.clone()))
}
