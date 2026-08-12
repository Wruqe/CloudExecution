use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(crate) struct Request {
    pub(crate) lang: String,
    pub(crate) code: String,
}

#[derive(Serialize)]
pub(crate) struct Response {
    pub(crate) stdout: String,
    pub(crate) stderr: String,
    pub(crate) success: bool,
}
