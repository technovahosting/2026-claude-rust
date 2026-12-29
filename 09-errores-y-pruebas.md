# 9. Errores y pruebas en una API

**Tiempo:** 4 horas (1 de lectura, 3 de práctica). **Ejercicio:** [ejercicios/07-api](ejercicios/07-api).

## Qué es

Una API buena falla bien: responde con el **código HTTP correcto** y un **mensaje claro**, y no se cae.
En Rust eso se hace con lo que ya sabes: un `enum` de errores (lección 5) y un trait (lección 6).

Y una API en la que se puede confiar tiene **pruebas**. Con Axum se prueba la aplicación entera sin abrir un puerto.

## Un tipo de error para toda la API

```rust
use axum::{Json, http::StatusCode, response::{IntoResponse, Response}};
use serde_json::json;

#[derive(Debug)]
enum ErrorApi {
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
```

`IntoResponse` es el trait que Axum pide a todo lo que sale de un manejador. Al implementarlo, tu error **sabe convertirse en respuesta**.
Ahora los manejadores devuelven `Result` y usan `?`:

```rust
async fn ver(State(estado): State<Estado>, Path(id): Path<u64>) -> Result<Json<Tarea>, ErrorApi> {
    let almacen = estado.almacen.lock().await;
    almacen.tareas.iter().find(|t| t.id == id).cloned().map(Json).ok_or(ErrorApi::NoEncontrada)
}
```

Lee la última línea paso a paso: busca (`find` da un `Option<&Tarea>`), copia la tarea encontrada (`cloned`),
la envuelve en `Json` (`map`) y convierte el `None` en error (`ok_or`).

Fíjate en el orden: primero `cloned` y después la respuesta. La tarea encontrada es un préstamo de algo que está
dentro del candado, y el candado se suelta al terminar la función. Por eso hay que copiarla antes de que salga.
Es el mismo motivo del `clone()` de `listar` en la lección 8.

El `match` del error no tiene `_`. Si mañana añades una variante, el compilador te obliga a decidir su código HTTP.

## Qué código para cada cosa

| Situación | Código |
|---|---|
| Todo bien, con cuerpo | 200 |
| Se creó algo | 201 |
| Todo bien, sin cuerpo (por ejemplo, al borrar) | 204 |
| El pedido está mal formado | 400 |
| No existe | 404 |
| El JSON se entiende, pero los datos no valen | 422 |
| Falló algo nuestro (la base de datos, un fallo del programa) | 500 |

¿400 o 422? La diferencia es sutil, y no todas las API la usan igual. 400 dice «no entiendo lo que mandaste»:
un JSON roto, por ejemplo. 422 dice «te entiendo, pero lo que pides no vale»: un título vacío, una fecha en el pasado.
Lo importante es elegir un criterio y usarlo igual en toda la API.

Los rechazos de los extractores (JSON mal escrito, campo que falta, ruta con letras donde va un número)
los responde Axum con sus propios códigos. Mira cuáles en la página de extractores de [recursos](recursos.md)
y pruébalos con `curl`.

Por ejemplo, en axum 0.8: si el cuerpo no es JSON válido, responde 400; si es JSON pero le falta un campo, 422;
y si falta la cabecera `Content-Type: application/json`, 415. Compruébalo en la documentación de tu versión,
porque estos detalles pueden cambiar.

## Errores de dentro

Cuando falla algo interno, hay dos reglas:

1. **Al cliente, poco**: un 500 y un mensaje general. El detalle (nombres de tablas, rutas de archivos) no se envía.
2. **Al registro, todo**: el error completo se escribe donde tú lo puedas leer.

```rust
enum ErrorApi {
    NoEncontrada,
    TituloVacio,
    Interno(String),
}

// en into_response:
ErrorApi::Interno(detalle) => {
    eprintln!("error interno: {detalle}");
    (StatusCode::INTERNAL_SERVER_ERROR, "error interno")
}
```

Para que `?` convierta solo un error ajeno en el tuyo, se implementa `From`:

```rust
impl From<std::io::Error> for ErrorApi {
    fn from(error: std::io::Error) -> Self {
        ErrorApi::Interno(error.to_string())
    }
}
```

Con ese `impl`, una línea como `std::fs::read_to_string(ruta)?` dentro de un manejador que devuelve `Result<_, ErrorApi>`
ya compila: si falla, `?` llama a `from`, el error se convierte en `Interno` y el cliente recibe un 500.

¿Por qué no enviar el detalle al cliente? Porque un mensaje como «no se pudo abrir el archivo de clientes en tal carpeta»
le cuenta a cualquiera cómo está armado tu servidor. Además, al cliente no le sirve: no puede arreglarlo.
Lo que necesita saber es que el fallo no fue suyo y que puede intentarlo más tarde.

En un proyecto real, en lugar de `eprintln!` se usa una biblioteca de registro como `tracing`. Queda fuera de este curso.

<!-- capitulo -->

## Pruebas

Tres cosas hacen que una API de Axum sea fácil de probar:

1. La aplicación se arma en una función `app() -> Router`, separada de `main`.
2. Un `Router` se puede llamar directamente con un pedido. No hace falta red.
3. `#[tokio::test]` permite pruebas `async`.

```toml
[dev-dependencies]
tower = { version = "0.5", features = ["util"] }
http-body-util = "0.1"
```

```rust
use axum::{body::Body, http::{Request, StatusCode}};
use http_body_util::BodyExt;      // da `collect`
use tower::ServiceExt;            // da `oneshot`

#[tokio::test]
async fn tarea_inexistente_da_404() {
    let pedido = Request::get("/tareas/99").body(Body::empty()).unwrap();
    let respuesta = app().oneshot(pedido).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::NOT_FOUND);

    let bytes = respuesta.into_body().collect().await.unwrap().to_bytes();
    let cuerpo: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert!(cuerpo["error"].is_string());
}
```

Aquí sí hay `unwrap()`: es una prueba. Si algo falla, queremos que se detenga y lo diga.

Las pruebas van en la carpeta `tests/` (prueban el programa desde fuera) o dentro del archivo, en un `mod tests`.
`tests/api.rs` del ejercicio tiene una función auxiliar, `pedir`, para no repetir estas líneas. Léela.

Qué probar, por cada ruta:

- El caso bueno: código y cuerpo.
- Cada error que puede dar: un 404, un 422.
- Que el cambio **queda guardado**: después de crear, pedirlo; después de borrar, que dé 404.

Ponle a cada prueba un nombre que diga qué comprueba, como `tarea_inexistente_da_404`. Cuando falle dentro de unos meses,
el nombre te dirá qué se rompió antes de leer el código. Y cada prueba arma su propia aplicación con `app()`:
cargo ejecuta las pruebas en paralelo, así que ninguna debe depender de lo que dejó otra.

## El error típico del compilador

**Uno: un error que no sabe ser respuesta.**

Si un manejador devuelve `Result<Json<Tarea>, MiError>` y `MiError` no implementa `IntoResponse`,
sale el mismo `Handler<_, _> is not satisfied` de la lección 8. Es la causa número 3 de aquella lista.

**Dos: `?` con un error que no se puede convertir.**

```
error[E0277]: `?` couldn't convert the error to `ErrorApi`
  |
  |     let texto = std::fs::read_to_string("datos.txt")?;
  |                                                     ^ the trait `From<std::io::Error>` is not implemented for `ErrorApi`
```

Léelo: dice qué `From` falta. Se escribe ese `impl From` o se usa `map_err`.

**Tres: una prueba que falla.** No es del compilador, pero también hay que saber leerlo:

```
---- reto_1_borrar stdout ----
thread 'reto_1_borrar' panicked at tests/api.rs:82:5:
assertion `left == right` failed
  left: 405
 right: 204
```

`left` es lo que respondió tu API; `right`, lo que esperaba la prueba. Un 405 significa «esa ruta existe, pero no acepta ese método»:
falta añadir `.delete(...)` a la ruta.

## Pídeselo al agente

> En ejercicios/07-api añade una regla: el título no puede pasar de 80 caracteres. Variante nueva en ErrorApi,
> código 422, mensaje claro. Añade pruebas: una con 80 caracteres que pasa y otra con 81 que falla.
> Cuenta caracteres, no bytes. Ejecuta cargo check, clippy y test y muéstrame el resultado.

## Revisa lo que hizo

- `cargo check`, `cargo clippy`, `cargo test`, ejecutados por ti. Cuenta las pruebas: ¿hay más que antes?
- **¿La prueba prueba algo?** Rompe el código a propósito (cambia 80 por 800) y mira si alguna prueba falla. Si no falla ninguna, la prueba no sirve.
- **¿Cambió una prueba que ya existía** para que pasara? Mira el `git diff` de `tests/`. Una prueba vieja solo se cambia si cambió el requisito.
- ¿Contó con `.chars().count()` o con `.len()`? `.len()` cuenta bytes: «ñ» vale 2.
- ¿El `match` de `into_response` sigue sin `_`?
- ¿Algún mensaje de error enseña detalles internos al cliente?
- ¿Hay `unwrap()` fuera de las pruebas?

## Práctica

1. Termina los tres retos de `ejercicios/07-api`: las siete pruebas en verde.
2. Añade a mano un error nuevo (por ejemplo, título repetido, con código 409) y dos pruebas.
3. Haz el pedido de arriba al agente y revisa con la lista.

## Listo cuando…

- Las siete pruebas pasan, más las tuyas.
- Ningún manejador tiene `unwrap()`.
- Explicas qué hace `impl IntoResponse for ErrorApi`.
- Sabes romper el código a propósito para comprobar una prueba.

Siguiente: [10. Base de datos y despliegue](10-datos-y-despliegue.md)
