use axum::{extract::{rejection::JsonRejection, Json, State}, http::StatusCode};
use serde_json::{json, Value};

use crate::{utils::json, models::user::AuthCreds, CoreState};

pub async fn login(
  State(_core_state): State<CoreState>,
  payload: Result<Json<AuthCreds>, JsonRejection>
) -> (StatusCode, Json<Value>) {
  // Check payload
  if payload.is_err(){
    return json::construct_error(payload.err().unwrap());
  }

  

  (StatusCode::OK, Json(json!(payload.unwrap().0)))
}