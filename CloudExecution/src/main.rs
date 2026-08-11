use axum::{
    Json, Router, http::{request, response}, routing::{get, post}
};
use serde::{Deserialize, Serialize};
use tokio::process::Command; 
use tokio::sync::oneshot;
use tokio::time::timeout;
use std::{os::unix::process, process::Output, time::Duration};
use std::{fs, io::stdout};

#[derive(Deserialize)]
struct Request {
lang: String,
code: String
}

#[derive(Serialize)]
struct Response {
    stdout: String,
    stderr: String,
    success: bool
}

async fn execute(Json(request): Json<Request>) -> Json<Response>{
    let file = String::from("Main.py"); 

    fs::write(&file, request.code)
        .expect("failed to write to python file");

    let result = timeout(
    Duration::from_secs(10),
    Command::new("python3")
        .arg(&file)
        .kill_on_drop(true)
        .output(),
        ).await;
    
    let output = match result {
        Ok(process_res) => {
            process_res.unwrap()
        }
        Err(_) =>
            return Json(Response { stdout:String::new(), stderr: String::from("Exexution timed out"), success: false })
    };
    
    let stdout = String::from_utf8_lossy(&output.stdout).to_string(); 

    println!("output of {} is: {}",file, stdout); 

    Json(
        Response{
            stdout: stdout,
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            success: output.status.success()
        }
    )
}

#[tokio::main]
async fn main() {

    let app = axum::Router::new()
        .route("/execute", post(execute));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    
    axum::serve(listener, app)
        .await
        .unwrap();

}
