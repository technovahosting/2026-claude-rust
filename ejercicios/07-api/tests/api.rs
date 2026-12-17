//! Pruebas de la API. No abren ningún puerto: le pasan el pedido al `Router` directamente.
//! En las pruebas sí se usa `expect`: si algo falla aquí, queremos que la prueba se detenga.

use api_tareas::app;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt; // da el método `collect` para leer el cuerpo
use serde_json::{Value, json};
use tower::ServiceExt; // da el método `oneshot`

/// Hace un pedido a la aplicación y devuelve el código y el cuerpo como JSON (`Null` si no hay JSON).
async fn pedir(app: &Router, metodo: &str, ruta: &str, cuerpo: Option<Value>) -> (StatusCode, Value) {
    let pedido = Request::builder().method(metodo).uri(ruta);
    let pedido = match cuerpo {
        Some(valor) => pedido
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(valor.to_string())),
        None => pedido.body(Body::empty()),
    }
    .expect("el pedido de prueba está bien armado");

    // `clone` del Router: las copias comparten el mismo estado (por el `Arc`).
    let respuesta = app.clone().oneshot(pedido).await.expect("el router no falla");
    let codigo = respuesta.status();
    let bytes = respuesta
        .into_body()
        .collect()
        .await
        .expect("se puede leer el cuerpo")
        .to_bytes();
    (codigo, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn crear(app: &Router, titulo: &str) -> Value {
    let (codigo, tarea) = pedir(app, "POST", "/tareas", Some(json!({ "titulo": titulo }))).await;
    assert_eq!(codigo, StatusCode::CREATED);
    tarea
}

#[tokio::test]
async fn salud_responde() {
    let (codigo, _) = pedir(&app(), "GET", "/salud", None).await;
    assert_eq!(codigo, StatusCode::OK);
}

#[tokio::test]
async fn crear_y_listar() {
    let app = app();
    let tarea = crear(&app, "  comprar pan ").await;
    assert_eq!(tarea["id"], 1);
    assert_eq!(tarea["titulo"], "comprar pan");
    assert_eq!(tarea["hecha"], false);

    let (codigo, lista) = pedir(&app, "GET", "/tareas", None).await;
    assert_eq!(codigo, StatusCode::OK);
    assert_eq!(lista.as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn titulo_vacio_da_422() {
    let (codigo, cuerpo) = pedir(&app(), "POST", "/tareas", Some(json!({ "titulo": "   " }))).await;
    assert_eq!(codigo, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(cuerpo["error"].is_string(), "el error llega como JSON con el campo «error»");
}

#[tokio::test]
async fn tarea_inexistente_da_404() {
    let (codigo, cuerpo) = pedir(&app(), "GET", "/tareas/99", None).await;
    assert_eq!(codigo, StatusCode::NOT_FOUND);
    assert!(cuerpo["error"].is_string());
}

#[tokio::test]
async fn reto_1_borrar() {
    let app = app();
    crear(&app, "regar").await;

    let (codigo, _) = pedir(&app, "DELETE", "/tareas/1", None).await;
    assert_eq!(codigo, StatusCode::NO_CONTENT);

    let (codigo, _) = pedir(&app, "GET", "/tareas/1", None).await;
    assert_eq!(codigo, StatusCode::NOT_FOUND);

    let (codigo, _) = pedir(&app, "DELETE", "/tareas/1", None).await;
    assert_eq!(codigo, StatusCode::NOT_FOUND, "borrar dos veces da 404 la segunda");
}

#[tokio::test]
async fn reto_2_marcar_hecha() {
    let app = app();
    crear(&app, "regar").await;

    let (codigo, tarea) = pedir(&app, "PATCH", "/tareas/1", Some(json!({ "hecha": true }))).await;
    assert_eq!(codigo, StatusCode::OK);
    assert_eq!(tarea["hecha"], true);
    assert_eq!(tarea["titulo"], "regar");

    let (_, guardada) = pedir(&app, "GET", "/tareas/1", None).await;
    assert_eq!(guardada["hecha"], true, "el cambio tiene que quedar guardado");

    let (codigo, _) = pedir(&app, "PATCH", "/tareas/99", Some(json!({ "hecha": true }))).await;
    assert_eq!(codigo, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn reto_3_filtrar_por_hecha() {
    let app = app();
    crear(&app, "regar").await;
    crear(&app, "barrer").await;
    // Para no depender del reto 2, esta prueba solo usa tareas sin hacer.
    let (codigo, hechas) = pedir(&app, "GET", "/tareas?hecha=true", None).await;
    assert_eq!(codigo, StatusCode::OK);
    assert_eq!(hechas.as_array().map(Vec::len), Some(0), "ninguna está hecha todavía");

    let (_, pendientes) = pedir(&app, "GET", "/tareas?hecha=false", None).await;
    assert_eq!(pendientes.as_array().map(Vec::len), Some(2));

    let (_, todas) = pedir(&app, "GET", "/tareas", None).await;
    assert_eq!(todas.as_array().map(Vec::len), Some(2));
}
