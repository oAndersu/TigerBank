
use axum::{
    extract::State,
    http::StatusCode,
    Json,
};
use sqlx::SqlitePool;
use serde_json::json;
use crate::models::cliente::NovoCliente;

pub async fn cadastrar_cliente(
    State(pool): State<SqlitePool>,
    Json(cliente): Json<NovoCliente>,
) -> Result<(StatusCode, Json<serde_json::Value>), StatusCode> {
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
    Ok(resultado) => Ok((
        StatusCode::CREATED,
        Json(json!({
            "cliente_id": resultado.last_insert_rowid(),
            "mensagem": "Cliente cadastrado com sucesso!"
        })),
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