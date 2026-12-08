
use serde::Deserialize;

#[derive(Deserialize)]
pub struct NovaTransferencia {
    pub conta_origem: i64,
    pub conta_destino: i64,
    pub valor: f64,
}
