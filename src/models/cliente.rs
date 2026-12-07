use serde::Deserialize;

#[derive(Deserialize)]
pub struct NovoCliente {
    pub nome: String,
    pub cpf: String,
}