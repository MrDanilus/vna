use axum::{
  extract::{rejection::JsonRejection, Json, State}, 
  http::StatusCode
};
use regex::Regex;
use serde_json::{json, Value};

use crate::{crypto::generators::session::Session, models::user::{AuthCreds, UserInDB}, utils::json, CoreState};

// POST /register handler
// Body:
// - login: String
// - password: String
// Response:
// - Auth Credentials
pub async fn register(
  State(core_state): State<CoreState>,
  payload: Result<Json<AuthCreds>, JsonRejection>
) -> (StatusCode, Json<Value>) {
  // Check endpoint enabled
  if let Some(state) = core_state.config.get_from(Some("Core"), "ALLOW_REGISTER") && state == "true" {}
  else {
    return (
      StatusCode::NOT_IMPLEMENTED,
      Json(json!({
        "error": "This endpoint is disabled"
      }))
    )
  }
  // Check payload
  let payload = if payload.is_err() {
    return json::construct_error(payload.err().unwrap())
  } else { payload.unwrap() };

  // TODO: Check if login is already used

  // Validate login and password
  let re_login = Regex::new(r"^[a-zA-Z0-9].{4,}*$").unwrap();
  if !re_login.is_match(&payload.login) {
    return (
      StatusCode::BAD_REQUEST,
      Json(json!({
        "error": "Login should contains only characters in a-z, A-Z, 0-9 \
        and length must be more than 4 characters"
      }))
    )
  }
  let spec_symbols = format!("[\"!@#$%^&*()_+`~№;:?{}{}<>/{},{}]", r"\{\}", r"\[\]", r"\", r"\.\|\*\-\+");
  let re_password = Regex::new(&format!("^([a-zA-Z0-9{}]|{spec_symbols}).{}$", r"\d", "{7,}")).unwrap();
  if !re_password.is_match(&payload.password) {
    return (
      StatusCode::BAD_REQUEST,
      Json(json!({
        "error": "Password must contains only special symbols, digits, letter characters, \
          and length must be 8 characters or more"
      }))
    )
  }

  // Try define user model
  let user = UserInDB::new(payload.0);
  // Handle error
  let user = if user.is_none() {
    return (
      StatusCode::INTERNAL_SERVER_ERROR,
      Json(json!({
        "error": "Failed to create user"
      }))
    )
  } else { user.unwrap() };

  // Check config variable
  if let Some(initdb_coll) = core_state.config.get_from(Some("MongoDB"), "INITDB_COLLECTION") {
    // Try save user in DB
    if user.save(initdb_coll, core_state.mongodb).await.is_none() {
      return (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({
          "error": "Failed to save user"
        }))
      )
    }
  } else {
    return (
      StatusCode::INTERNAL_SERVER_ERROR,
      Json(json!({
        "error": "INITDB_COLLECTION not defined in config"
      }))
    )
  }

  if let Some(auth_method) = core_state.config.get_from(Some("Core"), "AUTH_METHOD"){
    match auth_method {
      "session" => {
        let session = Session::new();
        match session {
          Ok(session) => {
            if let Err(err) = session.save(core_state.memcache) {
              (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": err})))
            } else {
              (StatusCode::OK, Json(json!(session)))
            }
          },
          Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": err})))
        }
      },
      "jwt" => {
        (StatusCode::NOT_IMPLEMENTED, Json(json!({"error": "Not implemented"})))
      },
      "double-tokens" => {
        (StatusCode::NOT_IMPLEMENTED, Json(json!({"error": "Not implemented"})))
      },
      _ => {
        (
          StatusCode::INTERNAL_SERVER_ERROR,
          Json(json!({
            "error": "AUTH_METHOD has unsupported value"
          }))
        )
      }
    }
  } else {
    (
      StatusCode::INTERNAL_SERVER_ERROR,
      Json(json!({
        "error": "AUTH_METHOD not defined in config"
      }))
    )
  }
  // TODO: write auth res return (session id / jwt / re-ac tokens)
  // TODO: Signatures: https://docs.rs/ring/latest/ring/signature/index.html#signing-and-verifying-with-ed25519
}