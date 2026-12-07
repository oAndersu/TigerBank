use serde::Deserialize;

#[derive(Deserialize)]
pub struct NovaConta {
    pub cliente_id: i64,
}