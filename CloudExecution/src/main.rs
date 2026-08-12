mod handler;
mod models;
mod processors;
mod config;
mod runner;
use axum::routing::post;
pub trait Process: Send + Sync {
    async fn process(&self, request: &Request) -> Json<Response>; 

use handler::execute;

#[tokio::main]
async fn main() {
    let app = axum::Router::new().route("/execute", post(execute));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}
