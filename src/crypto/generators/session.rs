use base64::{prelude::BASE64_STANDARD, Engine};
use ring::{rand, signature::{self, KeyPair}};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize)]
pub struct Session {
  pub session_uuid: String,
  pub signature: String,
  #[serde(skip_serializing)]
  pub pubkey: String,
  pub created: String,
  pub expire: String
}

impl Session {
  pub fn new() -> Result<Self, String> {
    // Generate ID for session
    let uuid = Uuid::now_v7().to_string();

    // Generate Ed25519 key pair for signature
    let rng = rand::SystemRandom::new();
    let pkcs8_bytes = signature::Ed25519KeyPair::generate_pkcs8(&rng)
      .map_err(|_| "Failed to begin sign session".to_string())?;
    let key_pair = signature::Ed25519KeyPair::from_pkcs8(pkcs8_bytes.as_ref())
      .map_err(|_| "Failed to begin sign session".to_string())?;

    // Create signature from login
    let sign = key_pair.sign(uuid.clone().as_bytes());
    // Extract public key for validation
    let peer_public_key_bytes = key_pair.public_key().as_ref();

    // Get now UTC timestamp
    let now = chrono::Utc::now();
    // Create expire UTC timestamp
    let thirty_minutes = chrono::TimeDelta::try_minutes(30)
      .ok_or("Failed to create timestamp".to_string())?;
    let expire = now.checked_add_signed(thirty_minutes)
      .ok_or("Failed to create timestamp".to_string())?;

    Ok(Self{
      session_uuid: uuid,
      signature: BASE64_STANDARD.encode(sign.as_ref()),
      pubkey: BASE64_STANDARD.encode(peer_public_key_bytes),
      created: now.to_rfc3339(),
      expire: expire.to_rfc3339()
    })
  }

  pub fn save(&self, db: memcache::Client) -> Result<(), String> {
    // Count expiration in seconds
    let now = chrono::DateTime::parse_from_rfc3339(&self.created)
      .map_err(|_| "Failed to read timestamp".to_string())?;
    let expire = chrono::DateTime::parse_from_rfc3339(&self.expire)
      .map_err(|_| "Failed to read timestamp".to_string())?;
    let delta = expire - now;

    db.set(&self.session_uuid, json!({
      "signature": self.signature,
      "pubkey": self.pubkey,
      "created": self.created,
      "expire": self.expire
    }).to_string(), delta.as_seconds_f32().min(0.0) as u32)
      .map_err(|_| "Failed to save session".to_string())?;
    // TODO: Add error logging
    Ok(())
  }

  pub fn delete(session_uuid: &str, db: memcache::Client) -> Result<(), String> {
    db.delete(session_uuid)
      .map_err(|_| "Failed to delete session".to_string())?;
    Ok(())
  }
}
