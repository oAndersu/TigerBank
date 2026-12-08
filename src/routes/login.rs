
use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use serde::Serialize;
use sqlx::SqlitePool;

use argon2::{
    Argon2,
    password_hash::{
        phc::PasswordHash,
        PasswordVerifier,
    },
};

use jsonwebtoken::{encode, EncodingKey, Header};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::models::usuario::{Claims, LoginUsuario};

#[derive(Serialize)]
pub struct RespostaLogin {
    pub mensagem: String,
    pub token: String,
}

pub async fn login(
    State(pool): State<SqlitePool>,
    Json(dados): Json<LoginUsuario>,
) -> Result<Json<RespostaLogin>, StatusCode> {
    if dados.cpf.trim().is_empty() || dados.senha.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Busca o hash da senha e o ID do cliente
    let usuario = sqlx::query_as::<_, (String, i64)>(
        "SELECT usuarios.senha_hash, usuarios.cliente_id
         FROM usuarios
         JOIN clientes ON usuarios.cliente_id = clientes.id
         WHERE clientes.cpf = ?"
    )
    .bind(dados.cpf.trim())
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // CPF não cadastrado ou sem usuário
    let (senha_hash, cliente_id) =
        usuario.ok_or(StatusCode::UNAUTHORIZED)?;

    // Interpreta o hash armazenado
    let hash = PasswordHash::new(&senha_hash)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Verifica a senha
    Argon2::default()
        .verify_password(dados.senha.as_bytes(), &hash)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Obtém o horário atual
    let agora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_secs();

    // Cria os dados do token
    let claims = Claims {
        sub: cliente_id.to_string(),
        exp: (agora + 3600) as usize,
    };

    // Obtém a chave secreta do .env
    let segredo = std::env::var("JWT_SECRET")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Gera o JWT
   let chave = EncodingKey::from_secret(segredo.as_bytes())
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

let token = encode(
    &Header::default(),
    &claims,
    &chave,
)
.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(RespostaLogin {
        mensagem: "Login realizado com sucesso!".to_string(),
        token,
    }))
}
