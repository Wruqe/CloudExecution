use std::path::PathBuf;
use std::time::Duration;

use tokio::time::timeout;

// This is just for when I spin up docker containeres for the code execution
#[derive(Debug, Clone)]
pub struct ResourceLimits {
    pub memory_mb: u64,
    pub cpus: f32,
    pub pids: u32,
    pub timeout: Duration,
}

// This is a really nice way of just setting a default value for my RL struct
impl Default for ResourceLimits{
    fn default() -> Self {
        Self { 
            memory_mb: 256, 
            cpus: 0.5,
            pids: 64, 
            timeout: Duration::from_secs(10)
        }
    }
    
}

#[derive(Debug, Clone)]
pub struct Mount {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub read_only: bool,
}

#[derive(Debug, Clone)]
pub struct ContainerSpec {
    pub image: String,
    pub command: Vec<String>,
    pub limits: ResourceLimits,
    pub mounts: Vec<Mount>,
    pub network_enabled: bool,
    pub read_only_root: bool, 
}



// This section is what returns from docker
#[derive(Debug)]
pub struct ExecutionResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub status: ExecutionStatus,
}

#[derive(Debug)]
pub enum ExecutionStatus {
    Success,
    RuntimeError,
    MemoryLimitExceeded,
    Timedout,
    Killed,
}

pub type DockerResult<T> = Result<T, DockerError>;
