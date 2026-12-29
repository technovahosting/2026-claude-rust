# 8. Primera API con Axum

**Tiempo:** 7,5 horas (2 de lectura, 5,5 de práctica), entre las semanas 5 y 6. **Ejercicio:** [ejercicios/07-api](ejercicios/07-api).

Los ejemplos son de **axum 0.8**. Si encuentras código con rutas como `/tareas/:id`, es de una versión anterior.

## Qué es

**Axum** es un marco web para Rust, del mismo equipo que Tokio. Tiene cuatro ideas:

| Idea | Qué es |
|---|---|
| **Router** | La tabla de rutas: qué función atiende cada dirección y método |
| **Manejador** | Una función `async` normal que atiende un pedido |
| **Extractores** | Los parámetros del manejador. Cada uno saca algo del pedido: la ruta, el JSON, el estado |
| **Respuesta** | Lo que devuelve el manejador: cualquier tipo que cumpla `IntoResponse` |

No hay controladores, ni anotaciones, ni objetos de pedido y respuesta. Son funciones y tipos.

Si vienes de Laravel o de Express: un manejador hace el trabajo de una acción de controlador o de un `app.get(...)`.
La diferencia está en los parámetros. En vez de recibir un objeto «pedido» y sacar de él lo que necesitas,
la función **declara** lo que necesita y Axum se lo entrega. Si no puede, por ejemplo porque el JSON está mal,
responde con un error sin llamar a tu función.

## Ejemplo mínimo

`Cargo.toml`:

```toml
[package]
name = "api-tareas"
version = "0.1.0"
edition = "2024"

[dependencies]
axum = "0.8.9"
tokio = { version = "1.54", features = ["macros", "rt-multi-thread", "net", "sync"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

`src/main.rs`:

```rust
use axum::{Router, routing::get};
use tokio::net::TcpListener;

async fn salud() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Router::new().route("/salud", get(salud));

    let escucha = TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(escucha, app).await
}
```

`cargo run` y abre `http://127.0.0.1:3000/salud`. La primera compilación tarda: baja y compila las dependencias. Las siguientes son rápidas.

En la documentación oficial verás `.unwrap()` en estas dos líneas. Aquí `main` devuelve `Result` y se usa `?`:
si el puerto está ocupado, el programa termina con el error en pantalla.

## Rutas

```rust
use axum::routing::{get, post};

let app = Router::new()
    .route("/salud", get(salud))
    .route("/tareas", get(listar).post(crear))          // dos métodos, misma dirección
    .route("/tareas/{id}", get(ver).delete(borrar));    // {id} es un parámetro
```

Si llega un pedido a una dirección que no está en la tabla, Axum responde 404. Si la dirección existe pero el método no,
por ejemplo un `PUT /tareas`, responde 405: método no permitido. No tienes que escribir nada para eso.

## Extractores

Lo que el manejador necesita, lo pide como parámetro. Axum lo saca del pedido:

| Extractor | Saca | Ejemplo |
|---|---|---|
| `Path<T>` | Los parámetros de la ruta | `/tareas/{id}` → `Path(id): Path<u64>` |
| `Query<T>` | Lo que va tras el `?` | `?hecha=true` → `Query(filtro): Query<Filtro>` |
| `Json<T>` | El cuerpo, leído como JSON | `Json(nueva): Json<NuevaTarea>` |
| `State<T>` | El estado compartido de la aplicación | `State(estado): State<Estado>` |

```rust
use axum::extract::Path;

async fn ver(Path(id): Path<u64>) -> String {
    format!("tarea {id}")
}
```

`Path(id): Path<u64>` es un patrón, como en `match`: abre el `Path` y deja el número en `id`.
Si alguien pide `/tareas/abc`, Axum responde con un error 400 él solo: tu función ni se entera.
El tipo valida la entrada.

Es una idea que se repite en todo Axum: en lugar de revisar los datos a mano con varios `if`, eliges un tipo
que solo puede contener datos válidos. Si `id` es `u64`, dentro de la función ya es un entero sin signo, sin más controles.

**Regla de orden:** el extractor que lee el cuerpo (`Json`) va **el último**. El cuerpo se puede leer una sola vez.

## JSON con serde

**serde** convierte entre structs y JSON. Basta con dos `derive`:

```rust
use axum::Json;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]              // se puede leer desde JSON
struct NuevaTarea {
    titulo: String,
}

#[derive(Clone, Serialize)]         // se puede escribir como JSON
struct Tarea {
    id: u64,
    titulo: String,
    hecha: bool,
}

async fn crear(Json(nueva): Json<NuevaTarea>) -> Json<Tarea> {
    Json(Tarea { id: 1, titulo: nueva.titulo, hecha: false })
}
```

Si el JSON llega sin `titulo`, o con un número en su lugar, Axum rechaza el pedido antes de llamar a tu función.
Un campo que puede faltar se declara `Option<String>`.

serde usa el nombre del campo tal cual: `titulo` en el struct es `"titulo"` en el JSON.
Si el JSON trae un campo de más, por defecto se ignora, sin error.

<!-- capitulo -->

## Respuestas

Un manejador puede devolver, entre otras cosas:

| Devuelve | Resultado |
|---|---|
| `&'static str` o `String` | Texto, código 200 |
| `Json<T>` | JSON, código 200 |
| `StatusCode` | Solo un código, sin cuerpo |
| `(StatusCode, Json<T>)` | Código y cuerpo |
| `Result<T, E>` | `T` si va bien, `E` si falla. Los dos deben cumplir `IntoResponse` (lección 9) |

```rust
use axum::http::StatusCode;

async fn crear(Json(nueva): Json<NuevaTarea>) -> (StatusCode, Json<Tarea>) {
    let tarea = Tarea { id: 1, titulo: nueva.titulo, hecha: false };
    (StatusCode::CREATED, Json(tarea))
}
```

El código de estado es parte del contrato de la API. 201 dice «se creó algo nuevo»; 200, «aquí tienes lo que pediste»;
204, «hecho, y no hay nada que mostrar», lo habitual al borrar. Quien use tu API, sea una página o una aplicación
del celular, decide qué hacer leyendo ese número antes que el cuerpo.

## Estado compartido

Los manejadores necesitan compartir cosas: una lista en memoria, la conexión a la base de datos.
Aquí se junta todo lo anterior. Cada pedido corre en su propia tarea, quizá en otro hilo.
La regla de la lección 3 sigue valiendo: muchos lectores o un escritor.

```rust
use std::sync::Arc;
use axum::extract::State;
use tokio::sync::Mutex;

#[derive(Clone, Default)]
struct Estado {
    tareas: Arc<Mutex<Vec<Tarea>>>,
}

async fn listar(State(estado): State<Estado>) -> Json<Vec<Tarea>> {
    let tareas = estado.tareas.lock().await;      // toma el candado
    Json(tareas.clone())
}                                                 // el candado se suelta aquí, solo

let app = Router::new()
    .route("/tareas", get(listar))
    .with_state(Estado::default());
```

| Pieza | Para qué |
|---|---|
| `Arc<…>` | Varios dueños del mismo dato. Clonarlo copia un puntero y suma uno a un contador. No copia los datos |
| `Mutex<…>` | Solo uno entra a la vez. `lock()` da el permiso; al salir de la llave se devuelve |
| `#[derive(Clone)]` en `Estado` | Axum entrega una copia del estado a cada pedido. Es barata: solo copia el `Arc` |

Juntas, las dos piezas dicen: «muchos pueden tener la lista, pero solo uno a la vez la toca».

Aquí hay dos `clone()` que **sí** tienen motivo. El del `Estado`: es el modo de compartir.
Y `tareas.clone()` en `listar`: la respuesta tiene que salir de la función y el candado se queda dentro.
Saber distinguir un `clone()` con motivo de uno puesto para callar al compilador es media lección 3.

Fíjate también en cuánto dura el candado en `listar`: se toma, se copia la lista y se suelta al terminar la función.
Mientras tanto, cualquier otro pedido que quiera la lista espera su turno. Por eso, con el candado tomado, solo trabajo rápido:
nada de llamar a otro servicio ni de esperar a la base de datos.

## El error típico del compilador

El error más famoso de Axum:

```
error[E0277]: the trait bound `fn(Json<NuevaTarea>, State<Estado>) -> impl Future<Output = Json<Tarea>> {crear}: Handler<_, _>` is not satisfied
  |
  |     .route("/tareas", post(crear))
  |                       ---- ^^^^^ the trait `Handler<_, _>` is not implemented for fn item `fn(Json<NuevaTarea>, State<Estado>) -> ... {crear}`
```

Dice: «tu función `crear` no sirve como manejador». No dice por qué. Las causas, de más a menos frecuente:

1. `Json` no está el último. En el ejemplo va antes que `State`.
2. Un parámetro no es un extractor, o le falta `#[derive(Deserialize)]` al tipo de dentro.
3. Lo que devuelve no cumple `IntoResponse`. Por ejemplo, `Json<Tarea>` y a `Tarea` le falta `Serialize`.
4. El tipo de `State<…>` no es el mismo que se pasó a `with_state`.
5. La función no es `async`.

Una forma de encontrar la causa sin ayuda: quita los parámetros del manejador uno por uno hasta que compile.
El último que quitaste es el culpable. Con un manejador de dos o tres parámetros, se encuentra en un minuto.

Axum trae una ayuda para este caso: poner `#[axum::debug_handler]` encima del manejador da un mensaje mucho más claro.
Necesita activar la característica `macros` de axum. Compruébalo en la documentación de tu versión antes de usarlo.

Otro que verás al arrancar, y no es del compilador:

```
Error: Os { code: 98, kind: AddrInUse, message: "Address already in use" }
```

El puerto está ocupado: hay otra copia del servidor corriendo. El número del código cambia según el sistema.

En Windows el mensaje y el código son otros, pero dicen lo mismo. Busca la terminal donde quedó corriendo
el servidor anterior y detenlo con Ctrl+C, o cambia el puerto en el código.

<!-- capitulo -->

## Pídeselo al agente

> En ejercicios/07-api, lee src/lib.rs y tests/api.rs. No cambies nada todavía.
> Explícame, pedido por pedido, qué pasa desde que llega POST /tareas hasta que sale la respuesta:
> qué extractor actúa, cuándo se toma el candado y cuándo se suelta.

Y después, para un proyecto tuyo:

> Con axum 0.8 y tokio, añade una ruta PUT /notas/{id} que reemplace el texto de una nota.
> Sigue el estilo del archivo. Responde 404 si no existe. Añade su prueba. Comprueba con cargo check, clippy y test.

Nombrar la versión en el pedido evita que el agente use la sintaxis antigua.

El primer pedido no cambia nada a propósito. Antes de escribir código en un proyecto, conviene que el agente lo lea
y te lo explique: así compruebas que entendió cómo está armado, y tú aprendes el camino de un pedido.
Si en la explicación aparece algo que no coincide con el código, es una señal para no confiar a ciegas en lo que escriba después.

En el segundo pedido, fíjate en «sigue el estilo del archivo». Sin esa frase, el agente puede escribir la ruta nueva a su manera,
con otros nombres y otra forma de manejar errores, y el archivo queda mezclado. Un proyecto se lee mejor cuando todo está escrito igual.

## Revisa lo que hizo

- `cargo check`, `cargo clippy`, `cargo test`, ejecutados por ti.
- **Versión**: ¿las rutas usan `{id}`? ¿Arranca con `axum::serve`? Si ves `/:id` o `axum::Server::bind`, es código de versiones anteriores.
- **`Cargo.toml`**: ¿añadió dependencias? ¿Con qué versión? Compárala con crates.io.
- **Candados**: ¿cuánto tiempo los tiene tomados? No debe haber una llamada lenta (red, base de datos) con el candado tomado.
- **`unwrap()`** en manejadores: un panic ahí es un pedido roto. Tiene que haber un error con su código HTTP.
- **`clone()`**: cada uno con motivo. Clonar el estado, bien. Clonar la lista entera para buscar un elemento, mal.
- **Pruébalo a mano**, además de las pruebas:

```
curl -i http://127.0.0.1:3000/tareas
curl -i -X POST http://127.0.0.1:3000/tareas -H "Content-Type: application/json" -d "{\"titulo\":\"regar\"}"
```

`-i` muestra también la cabecera de la respuesta, con el código de estado: así ves si crear devuelve 201 y no 200.
Prueba también los casos malos: un JSON sin `titulo`, un id que no existe, un método equivocado.
Una API se conoce por cómo responde cuando el pedido está mal.

## Práctica

```
cargo test --manifest-path ejercicios/07-api/Cargo.toml
```

Cuatro pruebas pasan y tres fallan. Las que fallan son tus retos:

1. `DELETE /tareas/{id}`.
2. `PATCH /tareas/{id}` para marcar una tarea como hecha.
3. `GET /tareas?hecha=true` para filtrar (este es de la lección 9, si quieres dejarlo).

El reto 3 usa el extractor `Query`. Si lo dejas para la lección 9, no pasa nada: los otros dos no dependen de él.

Primera mitad (semana 5): arma en una carpeta vacía el ejemplo mínimo, sin copiar. Luego lee `ejercicios/07-api` entero.
Segunda mitad (semana 6): los retos.

Arma el ejemplo sin copiar aunque tardes. Equivocarte en el orden de los extractores o en un `derive` ahora,
con un programa de veinte líneas, es mucho mejor que descubrirlo dentro de un proyecto grande.

## Listo cuando…

- Tu servidor responde en el navegador.
- Los retos 1 y 2 pasan.
- Explicas qué hacen `Arc` y `Mutex`, cada uno en una frase.
- Ves el error `Handler<_, _> is not satisfied` y repasas las cinco causas sin asustarte.

Siguiente: [9. Errores y pruebas](09-errores-y-pruebas.md)
