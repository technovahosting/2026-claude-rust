# 7. Async con Tokio (lo justo)

**Tiempo:** 3,5 horas (1 de lectura, 2,5 de práctica). **Ejercicio:** [ejercicios/06-async](ejercicios/06-async).

## Qué es

Un servidor web pasa casi todo el tiempo **esperando**: a la red, a la base de datos, a otro servicio.
Con `async`, mientras una tarea espera, el mismo hilo atiende otra. Así pocos hilos atienden miles de conexiones.

Si usaste `async` y `await` en JavaScript o en Python, la idea es la misma. Tres diferencias:

1. Rust **no trae el motor** que ejecuta las tareas. Se añade como biblioteca. El más usado es **Tokio**, y Axum funciona sobre él.
2. Llamar a una función `async` **no hace nada**. Devuelve un «futuro». Empieza a trabajar cuando le pones `.await`.
3. `.await` se escribe **detrás**: `tarea().await`.

## Ejemplo mínimo

`Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1.54", features = ["macros", "rt-multi-thread", "time"] }
```

Tokio viene en piezas que se activan con `features`. `macros` da `#[tokio::main]`; `rt-multi-thread` da el motor con varios hilos;
`time` da las esperas. `features = ["full"]` las activa casi todas: es lo más cómodo para empezar, y compila más lento.

`src/main.rs`:

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn preparar(nombre: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{nombre} listo")
}

#[tokio::main]
async fn main() {
    // Uno tras otro: 500 ms
    let cafe = preparar("café", 200).await;
    let pan = preparar("pan", 300).await;

    // Los dos a la vez: 300 ms
    let (cafe2, pan2) = tokio::join!(preparar("café", 200), preparar("pan", 300));

    println!("{cafe} {pan} {cafe2} {pan2}");
}
```

`#[tokio::main]` arranca el motor y ejecuta tu `main` dentro.

Fíjate en los números del ejemplo. Con dos `.await` seguidos, el pan no empieza hasta que termina el café: 200 más 300.
Con `join!` los dos esperan al mismo tiempo, y el total es lo que tarda el más lento.
Es como en una cocina: no hace falta mirar el agua hasta que hierva para poner el pan a tostar.

## Las cuatro piezas que usarás

| Pieza | Qué hace |
|---|---|
| `.await` | Espera un futuro. Mientras tanto, el hilo atiende otras tareas |
| `tokio::join!(a, b)` | Espera varios futuros a la vez y devuelve todos los resultados |
| `tokio::spawn(futuro)` | Lanza una tarea independiente. Devuelve un «handle» para esperar su resultado |
| `tokio::time::timeout(d, futuro)` | Espera, pero con un límite de tiempo |

Con Axum casi no llamarás a `spawn`: Axum lanza una tarea por cada conexión. Tú escribes funciones `async` y pones `.await`.

Una diferencia entre `join!` y `spawn`: con `join!`, los futuros avanzan dentro de la misma tarea, y si esa tarea se cancela,
se cancelan con ella. Con `spawn`, la tarea nueva sigue sola aunque nadie espere su resultado.

## Dos reglas para no romper el servidor

**No bloquees el hilo.** Dentro de una función `async`, nada que tarde y no tenga `.await`:

| En lugar de | Usa |
|---|---|
| `std::thread::sleep` | `tokio::time::sleep(...).await` |
| Leer archivos con `std::fs` en cada pedido | `tokio::fs` |
| Un cálculo largo | `tokio::task::spawn_blocking` |

Si bloqueas, ese hilo deja de atender a todos los demás. No da error: el servidor se vuelve lento.

Un ejemplo para verlo: un servidor con cuatro hilos y cuatro pedidos que llaman a `std::thread::sleep` durante un segundo.
En ese segundo no queda ningún hilo libre, y el quinto pedido espera aunque sea el más simple de todos.
Con `tokio::time::sleep`, los cuatro esperan sin ocupar ningún hilo.

**Cuidado con los candados.** Para compartir datos entre tareas se usa `Arc<Mutex<...>>` (lección 8).
Hay dos `Mutex`: el de `std::sync` y el de `tokio::sync`. Regla simple para este curso:
si vas a hacer `.await` con el candado tomado, usa el de Tokio. Y en todo caso, suéltalo pronto.

<!-- capitulo -->

## El error típico del compilador

**Uno: olvidar el `.await`.**

```rust
let cafe = preparar("café", 200);
println!("{}", cafe.len());
```

```
error[E0599]: no method named `len` found for opaque type `impl Future<Output = String>` in the current scope
  |
  |     println!("{}", cafe.len());
  |                         ^^^ method not found in `impl Future<Output = String>`
  |
help: consider `await`ing on the `Future` and calling the method on its `Output`
  |
  |     println!("{}", cafe.await.len());
  |                         ++++++
```

Léelo: `impl Future<Output = String>` significa «un futuro que dará un `String`». Todavía no es el `String`.
Si no usas el valor para nada, no hay error: solo un aviso, «unused implementer of `Future` that must be used»,
y la tarea **nunca se ejecuta**. No dejes pasar los avisos.

Esto es distinto de JavaScript. Allí una promesa empieza a trabajar apenas la creas, aunque nadie la espere.
En Rust, un futuro es una receta: describe el trabajo, pero no lo hace hasta que alguien lo espera con `.await`
o lo entrega al motor con `spawn`.

**Dos: `.await` fuera de una función `async`.**

```
error[E0728]: `await` is only allowed inside `async` functions and blocks
```

Pasa cuando escribes `.await` en una función normal, por ejemplo en un `main` sin `#[tokio::main]`.
El arreglo es marcar la función con `async`. Ojo: entonces quien la llama también tiene que esperarla.
`async` se contagia hacia arriba hasta llegar al motor, que en Axum ya está puesto.

**Tres: el más largo de todos.**

```
error: future cannot be sent between threads safely
  |
  = help: within `{async block}`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, Vec<u32>>`
note: future is not `Send` as this value is used across an await
```

Asusta, pero se lee como cualquier `E0277`. Busca **qué tipo** (`MutexGuard`) y **qué trait** (`Send`).
La nota dice dónde: el candado de `std` sigue tomado al llegar a un `.await`.
Arreglo: soltar el candado antes del `.await` (cerrando un bloque `{ }`), o usar el `Mutex` de Tokio.

¿Por qué pasa? Tokio puede mover una tarea de un hilo a otro cada vez que llega a un `.await`.
Todo lo que la tarea guarda en ese momento tiene que poder viajar entre hilos, es decir, ser `Send`.
El candado de `std` no lo es: lo tiene que soltar el mismo hilo que lo tomó. Por eso el compilador se niega.
En otros lenguajes lo descubrirías con un servidor colgado; aquí aparece al compilar.

## Pídeselo al agente

> Escribe una función async que reciba una lista de milisegundos, lance una tarea de Tokio por cada uno
> que espere ese tiempo, y devuelva cuántas terminaron antes de 1 segundo. Sin unwrap. Con una prueba
> que use #[tokio::test(start_paused = true)] y explícame qué hace start_paused.

Fíjate en que el pedido termina con una pregunta: así el agente no solo escribe, también te explica algo nuevo.

## Revisa lo que hizo

- `cargo check`, `cargo clippy`, `cargo test`. Mira que no queden avisos de futuros sin usar.
- Busca `std::thread::sleep` y `std::fs` dentro de funciones `async`.
- ¿Hay `.await` dentro de un bucle donde las tareas podían ir a la vez? Pregunta si es a propósito.
- ¿Qué hace con el `Result` de un handle? Un `unwrap()` ahí detiene todo si una tarea falla.
- ¿Añadió `features = ["full"]`? Para aprender está bien. Pregunta cuáles usa de verdad.
- ¿Puso `async` en funciones que no esperan nada? Sobra.

La pregunta del bucle merece un ejemplo. `for ms in lista { esperar(ms).await; }` espera cada tarea antes de empezar la siguiente:
tres esperas de un segundo tardan tres segundos. Si las tareas no dependen unas de otras, se pueden lanzar todas con `spawn`
y después esperar sus handles: el total baja a un segundo. Las pruebas del ejercicio miden justo esa diferencia.

## Práctica

```
cargo test --manifest-path ejercicios/06-async/Cargo.toml
```

Cuatro retos. Las pruebas miden el tiempo: si haces en fila lo que debía ir a la vez, fallan.
La primera vez cargo descarga Tokio: hace falta internet.

Para entender más, lee el [tutorial de Tokio](https://tokio.rs/tokio/tutorial). Con los tres primeros capítulos basta.

## Listo cuando…

- Las cuatro pruebas pasan.
- Explicas por qué `tokio::join!` tarda 300 ms y dos `.await` seguidos tardan 500.
- Dices qué pasa si una función `async` duerme con `std::thread::sleep`.

Siguiente: [8. Primera API con Axum](08-api-con-axum.md)
