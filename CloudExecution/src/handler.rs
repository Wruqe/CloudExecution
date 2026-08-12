use axum::Json;

use crate::{
    models::{Request, Response},
    processors::{JSProcessor, Process, PythonProcessor},
};

pub(crate) async fn execute(Json(request): Json<Request>) -> Json<Response> {
    let processor: Box<dyn Process> = match request.lang.as_str() {
        "python" => Box::new(PythonProcessor) as Box<dyn Process>,
        "javascript" => Box::new(JSProcessor) as Box<dyn Process>,
        _ => panic!("unsupported language"),
    };

    processor.process(&request).await
}
