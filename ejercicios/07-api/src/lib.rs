//! Lecciones 8 y 9: una API de tareas con Axum. Rutas, extractores, estado compartido, JSON y errores.
//!
//! Esta API ya funciona. Ejecuta `cargo test`: cuatro pruebas pasan y tres fallan.
//! Las que fallan son tus retos (están al final de este archivo y en `tests/api.rs`).
//! La primera vez, cargo descarga las dependencias: hace falta internet.

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::Mutex;

/// Lo que sale por la API. `Serialize` lo convierte en JSON.
#[derive(Debug, Clone, Serialize)]
pub struct Tarea {
    pub id: u64,
    pub titulo: String,
    pub hecha: bool,
}

/// Lo que llega al crear una tarea. `Deserialize` lo lee desde JSON.
#[derive(Debug, Deserialize)]
pub struct NuevaTarea {
    pub titulo: String,
}

/// Lo que llega al cambiar una tarea (reto 2).
#[derive(Debug, Deserialize)]
pub struct CambioTarea {
    pub hecha: bool,
}

/// Los datos, en memoria. Se pierden al apagar el servidor (la lección 10 los pasa a una base de datos).
#[derive(Default)]
struct Almacen {
    ultimo_id: u64,
    tareas: Vec<Tarea>,
}

/// El estado compartido entre todos los pedidos.
/// `Arc` permite que muchos lo tengan a la vez; `Mutex` deja que solo uno lo cambie en cada momento.
/// Clonar el `Estado` no copia los datos: solo copia el `Arc` (un puntero con contador).
#[derive(Clone, Default)]
pub struct Estado {
    almacen: Arc<Mutex<Almacen>>,
}

/// Los errores de la API. Cada uno sabe qué código HTTP y qué mensaje le toca.
#[derive(Debug)]
pub enum ErrorApi {
    NoEncontrada,
    TituloVacio,
}

impl IntoResponse for ErrorApi {
    fn into_response(self) -> Response {
        let (codigo, mensaje) = match self {
            ErrorApi::NoEncontrada => (StatusCode::NOT_FOUND, "la tarea no existe"),
            ErrorApi::TituloVacio => (StatusCode::UNPROCESSABLE_ENTITY, "el título no puede estar vacío"),
        };
        (codigo, Json(json!({ "error": mensaje }))).into_response()
    }
}

/// Arma la aplicación. Está aparte de `main` para poder probarla sin abrir un puerto.
pub fn app() -> Router {
    Router::new()
        .route("/salud", get(salud))
        .route("/tareas", get(listar).post(crear))
        .route("/tareas/{id}", get(ver))
        .with_state(Estado::default())
}

async fn salud() -> &'static str {
    "ok"
}

async fn listar(State(estado): State<Estado>) -> Json<Vec<Tarea>> {
    let almacen = estado.almacen.lock().await;
    // Este `clone` es necesario: la respuesta sale de aquí y el candado se suelta al terminar.
    Json(almacen.tareas.clone())
}

/// El extractor que lee el cuerpo (`Json`) va siempre el último.
async fn crear(
    State(estado): State<Estado>,
    Json(nueva): Json<NuevaTarea>,
) -> Result<(StatusCode, Json<Tarea>), ErrorApi> {
    let titulo = nueva.titulo.trim();
    if titulo.is_empty() {
        return Err(ErrorApi::TituloVacio);
    }
    let mut almacen = estado.almacen.lock().await;
    almacen.ultimo_id += 1;
    let tarea = Tarea { id: almacen.ultimo_id, titulo: titulo.to_string(), hecha: false };
    // Una copia se guarda y la otra se responde.
    almacen.tareas.push(tarea.clone());
    Ok((StatusCode::CREATED, Json(tarea)))
}

async fn ver(State(estado): State<Estado>, Path(id): Path<u64>) -> Result<Json<Tarea>, ErrorApi> {
    let almacen = estado.almacen.lock().await;
    almacen
        .tareas
        .iter()
        .find(|tarea| tarea.id == id)
        .cloned()
        .map(Json)
        .ok_or(ErrorApi::NoEncontrada)
}

// ---------------------------------------------------------------------------------------------
// Retos. Escribe cada manejador aquí debajo y añade su ruta en `app()`.
//
// Reto 1. DELETE /tareas/{id}
//   Borra la tarea. Responde 204 (StatusCode::NO_CONTENT) sin cuerpo, o 404 si no existe.
//   Firma sugerida:
//     async fn borrar(State(estado): State<Estado>, Path(id): Path<u64>) -> Result<StatusCode, ErrorApi>
//   Ruta: .route("/tareas/{id}", get(ver).delete(borrar))
//   Pista: busca el lugar con `.iter().position(|t| t.id == id)` y quita con `.remove(lugar)`.
//
// Reto 2. PATCH /tareas/{id} con el cuerpo {"hecha": true}
//   Cambia `hecha` y responde 200 con la tarea cambiada, o 404 si no existe.
//   Usa `CambioTarea` y recuerda: `Json` va el último.
//   Pista: `.iter_mut().find(...)` da un `Option<&mut Tarea>`.
//
// Reto 3. GET /tareas?hecha=true
//   Si llega `hecha`, lista solo las tareas con ese valor. Si no llega, las lista todas.
//   Pista: crea `struct Filtro { hecha: Option<bool> }` con `#[derive(Deserialize)]`
//   y recíbelo en `listar` con el extractor `axum::extract::Query<Filtro>`.
// ---------------------------------------------------------------------------------------------
