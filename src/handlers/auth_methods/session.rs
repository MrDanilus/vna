use axum::{extract::{rejection::JsonRejection, Json, State}, http::StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{CoreState, crypto::generators::session::Session, utils::json};

#[derive(Debug, Deserialize, Serialize)]
pub struct SessionCreds {
  pub session_uuid: String,
  pub signature: String,
  #[serde(skip_serializing)]
  pub pubkey: String,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct SessionUUID{
  pub uuid: String
}

pub async fn check(
  State(core_state): State<CoreState>,
  payload: Result<Json<SessionCreds>, JsonRejection>
) -> (StatusCode, Json<Value>) {
  // Check payload
  let payload = if payload.is_err() {
    return json::construct_error(payload.err().unwrap())
  } else { payload.unwrap() };

  

  (StatusCode::OK, Json(json!({"error": false})))
}

pub async fn delete(
  State(core_state): State<CoreState>,
  payload: Result<Json<SessionUUID>, JsonRejection>
) -> (StatusCode, Json<Value>) {
  // Check payload
  let payload = if payload.is_err() {
    return json::construct_error(payload.err().unwrap())
  } else { payload.unwrap() };

  // Remove session from memcached
  if let Err(err) = Session::delete(&payload.uuid, core_state.memcache){
    return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({
      "error": true,
      "msg": err
    })))
  }
  (StatusCode::OK, Json(json!({"error": false})))
}