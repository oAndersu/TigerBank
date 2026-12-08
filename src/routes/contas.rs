use axum::{
    extract::State,
    http::StatusCode,
    Json,
};

use sqlx::SqlitePool;

use crate::models::{
    conta::Conta,
    nova_conta::NovaConta,
};

pub async fn abrir_conta(
    State(pool): State<SqlitePool>,
    Json(nova_conta): Json<NovaConta>,
) -> Result<(StatusCode, Json<Conta>), StatusCode> {
    // Verifica se o cliente existe
    let cliente = sqlx::query_scalar::<_, i64>(
        "SELECT id FROM clientes WHERE id = ?"
    )
    .bind(nova_conta.cliente_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if cliente.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    // Cria a conta
    let resultado = sqlx::query(
        "INSERT INTO contas (cliente_id) VALUES (?)"
    )
    .bind(nova_conta.cliente_id)
    .execute(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let conta = Conta {
        id: resultado.last_insert_rowid(),
        cliente_id: nova_conta.cliente_id,
        saldo: 0.0,
    };

    Ok((StatusCode::CREATED, Json(conta)))
}

pub async fn consultar_conta(
    State(pool): State<SqlitePool>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> Result<Json<Conta>, StatusCode> {
    let resultado = sqlx::query_as::<_, (i64, i64, f64)>(
        "SELECT id, cliente_id, saldo
         FROM contas
         WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let (id, cliente_id, saldo) =
        resultado.ok_or(StatusCode::NOT_FOUND)?;

    let conta = Conta {
        id,
        cliente_id,
        saldo,
    };

    Ok(Json(conta))
}
