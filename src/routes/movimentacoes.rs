
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sqlx::SqlitePool;

use crate::models::transferencia::Movimentacao;

pub async fn listar_movimentacoes(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<Movimentacao>>, StatusCode> {
    let conta = sqlx::query_scalar::<_, i64>(
        "SELECT id FROM contas WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if conta.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    let movimentacoes = sqlx::query_as::<_, Movimentacao>(
        "SELECT id, conta_origem, conta_destino, valor, data
         FROM movimentacoes
         WHERE conta_origem = ? OR conta_destino = ?
         ORDER BY data DESC, id DESC"
    )
    .bind(id)
    .bind(id)
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(movimentacoes))
}
