use std::{fmt::format, mem, process::Command};

use crate::{
    config::ContainerSpec,
    config::DockerResult,
    config::ExecutionResult,
}

pub struct DockerRunner;

impl DockerRunner {
    pub fn new() -> Self {
        Self
    }
    pub async fn run(
        &self,
        spec: ContainerSpec,
    ) -> DockerResult<ExecutionResult>{
        let mut command = Command::new("docker");

        command.arg("run");
        command.arg("--rm"); 
    
        // Memory constraints
        let memory = format!("{}m", spec.limits.memory_mb); 
        command
        .arg("--memory")
        .arg(&memory)
        .arg("--memory-swap")
        .arg(&memory);


        // CPU constraints
        command.arg("--cpus")
            .arg(spec.limits.cpus.to_string());


        // Process contraints
        command.arg("--pids-limit")
            .arg(spec.limits.pids.to_string()); 
    }
}
