use axum::{
    extract::State,
    http::StatusCode,
    Extension,
    Json,
};

use serde::Serialize;
use sqlx::SqlitePool;
use crate::routes::auth::AuthUser;
use crate::models::transferencia::NovaTransferencia;

#[derive(Serialize)]
pub struct RespostaTransferencia {
    pub mensagem: String,
}

pub async fn transferir(
    State(pool): State<SqlitePool>,
    Extension(usuario): Extension<AuthUser>,
    Json(dados): Json<NovaTransferencia>,
) -> Result<(StatusCode, Json<RespostaTransferencia>), StatusCode> {
    // Validações iniciais
    if dados.valor <= 0.0 || !dados.valor.is_finite() {
        return Err(StatusCode::BAD_REQUEST);
    }

    if dados.conta_origem == dados.conta_destino {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Inicia uma transação SQL
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Verifica a conta de origem
    let origem = sqlx::query_as::<_, (i64, f64)>(
    "SELECT cliente_id, saldo FROM contas WHERE id = ?"
)
    .bind(dados.conta_origem)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let (cliente_id, saldo_origem) =
    origem.ok_or(StatusCode::NOT_FOUND)?;

    // Verifica se o usuário é dono da conta
    if cliente_id != usuario.cliente_id {
    return Err(StatusCode::FORBIDDEN);
}
    // Verifica a conta de destino
    let destino = sqlx::query_scalar::<_, i64>(
        "SELECT id FROM contas WHERE id = ?"
    )
    .bind(dados.conta_destino)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if destino.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    // Verifica se há saldo suficiente
    if saldo_origem < dados.valor {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Debita o valor da origem
    let debito = sqlx::query(
        "UPDATE contas
         SET saldo = saldo - ?
         WHERE id = ? AND saldo >= ?"
    )
    .bind(dados.valor)
    .bind(dados.conta_origem)
    .bind(dados.valor)
    .execute(&mut *tx)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if debito.rows_affected() != 1 {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Credita o valor no destino
    sqlx::query(
        "UPDATE contas
         SET saldo = saldo + ?
         WHERE id = ?"
    )
    .bind(dados.valor)
    .bind(dados.conta_destino)
    .execute(&mut *tx)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Registra a movimentação
    sqlx::query(
        "INSERT INTO movimentacoes
         (conta_origem, conta_destino, valor)
         VALUES (?, ?, ?)"
    )
    .bind(dados.conta_origem)
    .bind(dados.conta_destino)
    .bind(dados.valor)
    .execute(&mut *tx)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Confirma todas as alterações
    tx.commit()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((
        StatusCode::OK,
        Json(RespostaTransferencia {
            mensagem: "Transferência realizada com sucesso!".to_string(),
        }),
    ))
    
}
