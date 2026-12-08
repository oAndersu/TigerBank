
use axum::{
    body::Body,
    http::{Request, StatusCode, header::AUTHORIZATION},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, DecodingKey, Validation};

use crate::models::usuario::Claims;

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub cliente_id: i64,
}

pub async fn autenticar(
    mut request: Request<Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    // Obtém o cabeçalho Authorization
    let token = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|valor| valor.to_str().ok())
        .and_then(|valor| valor.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Obtém a chave secreta
    let segredo = std::env::var("JWT_SECRET")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let chave = DecodingKey::from_secret(segredo.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Valida assinatura e expiração
let dados_token = decode::<Claims>(
    token,
    &chave,
    &Validation::default(),
)
.map_err(|erro| {
    eprintln!("Erro ao validar JWT: {erro}");
    StatusCode::UNAUTHORIZED
})?;

    // Extrai o ID do cliente
    let cliente_id = dados_token
        .claims
        .sub
        .parse::<i64>()
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Disponibiliza o cliente para a rota
    request.extensions_mut().insert(AuthUser {
        cliente_id,
    });

    Ok(next.run(request).await)
}
