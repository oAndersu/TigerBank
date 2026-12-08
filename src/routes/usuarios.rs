
use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use serde::Serialize;
use sqlx::SqlitePool;

use argon2::{
    Argon2,
    password_hash::PasswordHasher,
};

use crate::models::usuario::NovoUsuario;

#[derive(Serialize)]
pub struct RespostaUsuario {
    pub mensagem: String,
}

pub async fn cadastrar_usuario(
    State(pool): State<SqlitePool>,
    Json(dados): Json<NovoUsuario>,
) -> Result<(StatusCode, Json<RespostaUsuario>), StatusCode> {
    if dados.senha.len() < 8 {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Verifica se o cliente existe
    let cliente = sqlx::query_scalar::<_, i64>(
        "SELECT id FROM clientes WHERE id = ?"
    )
    .bind(dados.cliente_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if cliente.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    // Gera um salt aleatório
   let senha_hash = Argon2::default()
    .hash_password(dados.senha.as_bytes())
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .to_string();
    
    // Salva somente o hash no banco
    let resultado = sqlx::query(
        "INSERT INTO usuarios (cliente_id, senha_hash)
         VALUES (?, ?)"
    )
    .bind(dados.cliente_id)
    .bind(senha_hash)
    .execute(&pool)
    .await;

    match resultado {
        Ok(_) => Ok((
            StatusCode::CREATED,
            Json(RespostaUsuario {
                mensagem: "Usuário cadastrado com sucesso!".to_string(),
            }),
        )),
        Err(sqlx::Error::Database(erro))
            if erro.is_unique_violation() =>
        {
            Err(StatusCode::CONFLICT)
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
