
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Extension,
    Json,
};

use sqlx::SqlitePool;

use crate::models::{
    conta::Conta,
    nova_conta::NovaConta,
};

use crate::routes::auth::AuthUser;

pub async fn abrir_conta(
    State(pool): State<SqlitePool>,
    Extension(usuario): Extension<AuthUser>,
    Json(nova_conta): Json<NovaConta>,
) -> Result<(StatusCode, Json<Conta>), StatusCode> {

    if nova_conta.cliente_id != usuario.cliente_id {
        return Err(StatusCode::FORBIDDEN);
    }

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
    Extension(usuario): Extension<AuthUser>,
    Path(id): Path<i64>,
) -> Result<Json<Conta>, StatusCode> {
    // Busca o proprietário da conta
    let dono = sqlx::query_scalar::<_, i64>(
        "SELECT cliente_id FROM contas WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let dono = dono.ok_or(StatusCode::NOT_FOUND)?;

    // Verifica se a conta pertence ao usuário autenticado
    if dono != usuario.cliente_id {
        return Err(StatusCode::FORBIDDEN);
    }

    // Consulta os dados da conta
    let resultado = sqlx::query_as::<_, (i64, i64, f64)>(
        "SELECT id, cliente_id, saldo
         FROM contas
         WHERE id = ?"
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let (id, cliente_id, saldo) = resultado;

    let conta = Conta {
        id,
        cliente_id,
        saldo,
    };

    Ok(Json(conta))
}
pub async fn listar_minhas_contas(
    State(pool): State<SqlitePool>,
    Extension(usuario): Extension<AuthUser>,
) -> Result<Json<Vec<Conta>>, StatusCode> {

    let contas = sqlx::query_as::<_, (i64, i64, f64)>(
        "SELECT id, cliente_id, saldo
         FROM contas
         WHERE cliente_id = ?
         ORDER BY id"
    )
    .bind(usuario.cliente_id)
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let contas = contas.into_iter()
        .map(|(id, cliente_id, saldo)| Conta {
            id,
            cliente_id,
            saldo,
        })
        .collect();

    Ok(Json(contas))
}