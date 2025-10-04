use openssl::ssl::{SslConnector, SslMethod};
use postgres_openssl::MakeTlsConnector;
use std::env;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_postgres::Client;

pub async fn connect() -> Arc<Mutex<Client>> {
    // Extract credentials
    let db_url = env::var("DB_URL").expect("DB_URL not set in .env");

    let builder = SslConnector::builder(SslMethod::tls()).expect("Failed to create SSL builder");
    let connector = MakeTlsConnector::new(builder.build());

    // Connect to the database
    let (client, connection) = tokio_postgres::connect(&db_url, connector)
        .await
        .expect("Failed to connect to PSQL DB");

    // Run the connection in a background task
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Connection error: {}", e);
        }
    });

    // Return the client wrapped in Arc<Mutex> for thread-safety
    Arc::new(Mutex::new(client))
}
