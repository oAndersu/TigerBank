
mod database;
mod models;
mod routes;

use axum::{
    routing::{get, post},
    Router,
    middleware,
};
use tower_http::services::ServeDir;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    
    let pool = database::connect_db().await?;

    let app = Router::new()
        .fallback_service(ServeDir::new("frontend"))
       .route(
    "/clientes",
    get(routes::clientes::listar_clientes)
     .post(routes::clientes::cadastrar_cliente),
)
     .route(
    "/contas",
    post(routes::contas::abrir_conta)
        .get(routes::contas::listar_minhas_contas)
        .route_layer(middleware::from_fn(routes::auth::autenticar)),
)

     .route(
    "/contas/{id}",
    get(routes::contas::consultar_conta)
        .route_layer(middleware::from_fn(routes::auth::autenticar)),
)
       .route(
    "/transferencias",
    post(routes::transferencias::transferir)
        .route_layer(middleware::from_fn(routes::auth::autenticar)),
)

   .route(
    "/contas/{id}/movimentacoes",
    get(routes::movimentacoes::listar_movimentacoes)
        .route_layer(middleware::from_fn(routes::auth::autenticar)),
)
       .route(
    "/usuarios",
    post(routes::usuarios::cadastrar_usuario),
)
       .route(
    "/login",
    post(routes::login::login),
)


        .with_state(pool);

    // Inicia o servidor
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await?;

    println!("Servidor iniciado em http://127.0.0.1:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
