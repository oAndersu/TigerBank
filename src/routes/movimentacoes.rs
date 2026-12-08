use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension,
    Json,
};

use sqlx::SqlitePool;

use crate::models::transferencia::Movimentacao;
use crate::routes::auth::AuthUser;

pub async fn listar_movimentacoes(
    State(pool): State<SqlitePool>,
    Extension(usuario): Extension<AuthUser>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<Movimentacao>>, StatusCode> {

    // Busca o proprietário da conta
    let conta = sqlx::query_scalar::<_, i64>(
        "SELECT cliente_id FROM contas WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let cliente_id = conta.ok_or(StatusCode::NOT_FOUND)?;

    // Verifica a propriedade da conta
    if cliente_id != usuario.cliente_id {
        return Err(StatusCode::FORBIDDEN);
    }

    // Busca as movimentações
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