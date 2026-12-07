use serde::Serialize;

#[derive(Serialize)]
pub struct Conta {
    pub id: i64,
    pub cliente_id: i64,
    pub saldo: f64,
}
