use argon2::{
  password_hash::{
    rand_core::OsRng, SaltString, PasswordHasher
  }, Argon2
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct AuthCreds{
  pub login: String,
  pub password: String
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UserInDB{
  pub login: String,
  pub h_pass: String,
  pub salt: String
}
impl UserInDB {
  pub fn new(auth_creds: AuthCreds) -> Option<Self>{
    // Define password and salt
    let password = auth_creds.password.as_bytes();
    let salt = SaltString::generate(&mut OsRng);
    // Hash password
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password, &salt);
    // Handle hashing error
    let password_hash = if password_hash.is_err(){
      // TODO: Add error logging
      return None
    } else { password_hash.unwrap() };

    // Define user model
    return Some(Self{
      login: auth_creds.login,
      h_pass: password_hash.serialize().to_string(),
      salt: salt.to_string()
    })
  }

  pub async fn save(self, initdb_coll: &str, db: mongodb::Database) -> Option<()>{
    // Open collection
    let coll = db.collection::<UserInDB>(initdb_coll);
    // Save in collection
    let res = coll.insert_one(self).await;
    // TODO: Add error logging
    return res.ok().map(|_| ());
  }
}