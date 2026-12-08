use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct NovoUsuario {
    pub cliente_id: i64,
    pub senha: String,
}

#[derive(Deserialize)]
pub struct LoginUsuario {
    pub cpf: String,
    pub senha: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}