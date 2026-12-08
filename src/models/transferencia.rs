
use serde::Deserialize;

#[derive(Deserialize)]
pub struct NovaTransferencia {
    pub conta_origem: i64,
    pub conta_destino: i64,
    pub valor: f64,
}

use serde::Serialize;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Movimentacao {
    pub id: i64,
    pub conta_origem: i64,
    pub conta_destino: i64,
    pub valor: f64,
    pub data: String,
}
