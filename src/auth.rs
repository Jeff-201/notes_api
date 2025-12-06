use actix_web::{post, web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use jsonwebtoken::{encode, Header, EncodingKey};
use argon2::{Argon2, password_hash::{SaltString, PasswordHasher, PasswordHash, PasswordVerifier}};
use rand_core::OsRng;
use crate::storage::AppState;
use sqlx::Row;

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
}

#[derive(Deserialize)]
pub struct RegisterReq {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginReq {
    pub username: String,
    pub password: String,
}

#[post("/auth/register")]
pub async fn register(state: web::Data<AppState>, body: web::Json<RegisterReq>) -> impl Responder {
    let password = &body.password;
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password.as_bytes(), &salt).unwrap().to_string();

    if let Some(pool) = &state.db_pool {
        let res = sqlx::query("INSERT INTO users (username, password_hash) VALUES (?, ?)")
            .bind(&body.username)
            .bind(&password_hash)
            .execute(pool).await;
        match res {
            Ok(_) => HttpResponse::Created().finish(),
            Err(e) => {
                eprintln!("DB error: {}", e);
                HttpResponse::InternalServerError().finish()
            }
        }
    } else {
        // No DB configured: registration not supported
        HttpResponse::BadRequest().body("Database not configured")
    }
}

#[post("/auth/login")]
pub async fn login(state: web::Data<AppState>, body: web::Json<LoginReq>) -> impl Responder {
    if let Some(pool) = &state.db_pool {
        let row = sqlx::query("SELECT password_hash FROM users WHERE username = ?")
            .bind(&body.username)
            .fetch_one(pool).await;

        match row {
            Ok(r) => {
                let hash: String = r.get("password_hash");
                let parsed = PasswordHash::new(&hash).unwrap();
                let argon2 = Argon2::default();
                if argon2.verify_password(body.password.as_bytes(), &parsed).is_ok() {
                    let secret = &state.jwt_secret;
                    let expiration = chrono::Utc::now().timestamp() as usize + 60*60*24;
                    let claims = Claims { sub: body.username.clone(), exp: expiration };
                    let token = encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_ref())).unwrap();
                    HttpResponse::Ok().json(serde_json::json!({"token": token}))
                } else {
                    HttpResponse::Unauthorized().finish()
                }
            }
            Err(_) => HttpResponse::Unauthorized().finish()
        }
    } else {
        HttpResponse::BadRequest().body("Database not configured")
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(register).service(login);
}
