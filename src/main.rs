
mod database;
mod models;
mod routes;

use axum::{
    routing::{get, post},
    Router,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Conecta ao banco e cria a tabela
    let pool = database::connect_db().await?;

    // Configura as rotas
    let app = Router::new()
        .route("/", get(|| async { "TigerBank" }))
       .route(
    "/clientes",
    get(routes::clientes::listar_clientes)
     .post(routes::clientes::cadastrar_cliente),
)
       .route(
    "/contas",
    post(routes::contas::abrir_conta),
)

       .route(
    "/contas/{id}",
    get(routes::contas::consultar_conta),
)
       .route(
    "/transferencias",
    post(routes::transferencias::transferir),
)

       .route(
    "/contas/{id}/movimentacoes",
    get(routes::movimentacoes::listar_movimentacoes),
)


        .with_state(pool);

    // Inicia o servidor
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await?;

    println!("Servidor iniciado em http://127.0.0.1:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
