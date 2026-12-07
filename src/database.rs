
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;

pub async fn connect_db() -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
       .filename("/home/anderson/Projetos/Tigerbank/banco.db")
        .create_if_missing(true)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS clientes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nome TEXT NOT NULL,
            cpf TEXT NOT NULL UNIQUE
        )"
    )
    .execute(&pool)
    .await?;

    sqlx::query(
    "CREATE TABLE IF NOT EXISTS contas (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        cliente_id INTEGER NOT NULL,
        saldo REAL NOT NULL DEFAULT 0.0,
        FOREIGN KEY (cliente_id) REFERENCES clientes(id)
    )"
)

    .execute(&pool)
    .await?;

    println!("Banco de dados conectado!");

    Ok(pool)
}
