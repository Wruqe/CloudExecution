mod handler;
mod models;
mod processors;

use axum::routing::post;

use handler::execute;

#[tokio::main]
async fn main() {
    let app = axum::Router::new().route("/execute", post(execute));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}
