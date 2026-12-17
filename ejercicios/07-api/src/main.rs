//! Arranca el servidor: `cargo run` y abre http://127.0.0.1:3000/salud

use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let escucha = TcpListener::bind("127.0.0.1:3000").await?;
    println!("Escuchando en http://127.0.0.1:3000");
    axum::serve(escucha, api_tareas::app()).await
}
