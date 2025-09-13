use axum::{extract::rejection::JsonRejection, http::StatusCode, Json};
use serde_json::{json, Value};

pub fn construct_error(reject_error: JsonRejection) -> (StatusCode, Json<Value>) {
  let res: (StatusCode, String) = match reject_error {
    JsonRejection::JsonDataError(err) => (StatusCode::BAD_REQUEST, err.to_string()),
    JsonRejection::JsonSyntaxError(err) => (StatusCode::BAD_REQUEST, err.to_string()),
    JsonRejection::MissingJsonContentType(_) => (
      StatusCode::BAD_REQUEST,
      "Missing `Content-Type: application/json` header".to_string(),
    ),
    JsonRejection::BytesRejection(_) => (
      StatusCode::INTERNAL_SERVER_ERROR,
      "Failed to buffer request body".to_string(),
    ),
    _ => (
      StatusCode::INTERNAL_SERVER_ERROR,
      "Unknown error".to_string(),
    ),
  };

  return (
    res.0, 
    Json(json!({ 
      "error": true,
      "message": res.1
    }))
  );
}