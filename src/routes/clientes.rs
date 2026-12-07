
use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use sqlx::SqlitePool;

use crate::models::cliente::NovoCliente;

pub async fn cadastrar_cliente(
    State(pool): State<SqlitePool>,
    Json(cliente): Json<NovoCliente>,
) -> Result<(StatusCode, String), StatusCode> {
    if cliente.nome.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    if cliente.cpf.len() != 11
        || !cliente.cpf.chars().all(|c| c.is_ascii_digit())
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let resultado = sqlx::query(
        "INSERT INTO clientes (nome, cpf)
         VALUES (?, ?)"
    )
    .bind(cliente.nome.trim())
    .bind(&cliente.cpf)
    .execute(&pool)
    .await;

    match resultado {
        Ok(_) => Ok((
            StatusCode::CREATED,
            "Cliente cadastrado com sucesso!".to_string(),
        )),
        Err(_) => Err(StatusCode::CONFLICT),
    }
}

pub async fn listar_clientes(
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<(i64, String, String)>>, StatusCode> {
     println!("GET /clientes foi chamado");
    let clientes = sqlx::query_as::<_, (i64, String, String)>(
        "SELECT id, nome, cpf FROM clientes"
        
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(clientes))
}