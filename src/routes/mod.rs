use axum::Router;

use crate::database;

mod web;

pub async fn create() -> Router {
    let db_client = database::psqldb::connect().await;
    println!("Connected to the database!");

    Router::new().nest("/web", web::routes(db_client.clone()))
}
