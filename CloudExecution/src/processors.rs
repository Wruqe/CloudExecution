use std::env::temp_dir;
use std::{fs, time::Duration};

use async_trait::async_trait;
use axum::Json;
use axum::extract::rejection::FailedToResolveHost;
use tempfile::tempdir; 
use tokio::{process::Command, time::timeout};
use crate::config::Mount;
use crate::{
   runner::DockerRunner
   config::ResourceLimits
   config::ContainerSpec
}
use crate::models::{Request, Response};

#[async_trait]
pub(crate) trait Process: Send + Sync {
    async fn process(&self, request: &Request) -> Json<Response>;
}

pub(crate) struct PythonProcessor{
    docker: DockerRunner,
}

impl PythonProcessor {
   pub fn new() -> Self{
    Self { docker: DockerRunner::new()}
    } 
}

#[async_trait]
impl Process for PythonProcessor {
    async fn process(&self, request: &Request) -> Json<Response> {
        let dir = temp_dir()?;
        let file = dir.path().join("main.py")

        fs::write(&file, &request.code)
            .expect("Failed to write Python file");
        let spec = ContainerSpec {
            image: String::from("python:3.13"),
            command: vec![
                String::from("python"),
                String::from("/input/Main.py")
            ],
            limits: ResourceLimits::default(),
            mounts: vec![
                Mount{
                    source: file, 
                    destination: "/input/Main.py".into(),
                    read_only: true,
                }
            ],
            network_enabled: false,
            read_only_root: true,
        }
        self.docker.rn(spec).await
    }
}

pub(crate) struct JSProcessor;

#[async_trait]
impl Process for JSProcessor {
    async fn process(&self, request: &Request) -> Json<Response> {
        let file = String::from("Main.js");
        fs::write(&file, &request.code).expect("failed to write to Javascript file");

        let mut command = Command::new("node");
        command.arg(&file);

        run_command(command).await
    }
}

async fn run_command(mut command: Command) -> Json<Response> {
    let result = timeout(Duration::from_secs(10), command.kill_on_drop(true).output()).await;

    let output = match result {
        Ok(process_res) => process_res.unwrap(),

        Err(_) => {
            return Json(Response {
                stdout: String::new(),
                stderr: String::from("Execution timed out"),
                success: false,
            });
        }
    };

    Json(Response {
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        success: output.status.success(),
    })
}
