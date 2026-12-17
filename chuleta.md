# Chuleta: Rust en una página

Para tener abierta mientras practicas. Si algo de aquí no se entiende, vuelve a su lección.

## cargo

| Orden | Qué hace |
|---|---|
| `cargo new nombre` | Crea un proyecto |
| `cargo check` | Revisa que compile (rápido) |
| `cargo run` | Compila y ejecuta |
| `cargo test` | Ejecuta las pruebas |
| `cargo test nombre` | Solo las pruebas cuyo nombre contiene ese texto |
| `cargo clippy` | Avisa de código dudoso |
| `cargo fmt` | Ordena el formato |
| `cargo add nombre` | Añade una dependencia |
| `cargo build --release` | Compila para publicar |
| `cargo doc --open` | Abre la documentación de tus dependencias |
| `rustc --explain E0382` | Explica un código de error |
| `rustup update` | Actualiza Rust |

## Variables y tipos

```rust
let x = 5;                 // no cambia
let mut y = 5;             // cambia
let z: u64 = 5;            // con tipo escrito
const MAXIMO: u32 = 100;   // constante
```

| Tipo | Ejemplo | Nota |
|---|---|---|
| `i32`, `i64` | `-5` | Enteros con signo |
| `u8`, `u32`, `u64`, `usize` | `5` | Sin signo. `usize` para tamaños y posiciones |
| `f64` | `2.5` | Decimal |
| `bool` | `true` | |
| `char` | `'ñ'` | Comillas simples |
| `&str` | `"hola"` | Texto prestado |
| `String` | `String::from("hola")` | Texto propio |
| `(i32, bool)` | `(1, true)` | Tupla. Se lee con `.0` y `.1` |
| `[i32; 3]` | `[1, 2, 3]` | Arreglo de tamaño fijo |
| `Vec<T>` | `vec![1, 2, 3]` | Lista |
| `HashMap<K, V>` | `HashMap::new()` | Clave y valor |
| `Option<T>` | `Some(1)`, `None` | Puede no estar |
| `Result<T, E>` | `Ok(1)`, `Err(e)` | Puede fallar |

Conversiones: `i64::from(x)` (no pierde), `u8::try_from(x)` (puede fallar: da `Result`), `"42".parse::<u32>()` (da `Result`),
`x.to_string()`, `texto.as_str()`.

## Propiedad y préstamos

Las tres reglas:

1. Cada valor tiene un solo dueño.
2. Cuando el dueño sale de su bloque, el valor se libera.
3. Préstamos: muchos de lectura (`&`) **o** uno de escritura (`&mut`). Y ninguno dura más que el dueño.

| Escribo | Significa |
|---|---|
| `let b = a;` | Mueve (si el tipo no es `Copy`). `a` ya no se puede usar |
| `let b = a.clone();` | Copia completa. Los dos valen |
| `let r = &a;` | Presta para leer |
| `let r = &mut a;` | Presta para cambiar. `a` tiene que ser `let mut` |
| `*r = 5;` | Cambia el valor que está detrás del préstamo |

| Firma | Quien llama… |
|---|---|
| `fn f(x: String)` | entrega el valor |
| `fn f(x: &str)` | lo presta para leer |
| `fn f(x: &mut String)` | lo presta para cambiar |
| `fn f() -> String` | recibe un valor propio |

Se copian solos (`Copy`): enteros, decimales, `bool`, `char`. Se mueven: `String`, `Vec`, `HashMap` y casi todo struct.

Para parámetros que solo leen: `&str` mejor que `&String`; `&[T]` mejor que `&Vec<T>`.

## Errores del compilador que más salen

| Código | Dice | Qué mirar |
|---|---|---|
| `E0382` | use of moved value | Dónde se movió. ¿Bastaba con prestar (`&`)? |
| `E0502` | cannot borrow as mutable because it is also borrowed as immutable | Qué préstamo de lectura sigue en uso |
| `E0499` | cannot borrow as mutable more than once | Dos `&mut` a la vez |
| `E0384` | cannot assign twice to immutable variable | Falta `mut`. ¿O no debía cambiar? |
| `E0596` | cannot borrow as mutable | La variable no es `let mut` |
| `E0106` | missing lifetime specifier | Devuelves un préstamo. ¿De quién? Quizá toca devolver un valor propio |
| `E0597` | borrowed value does not live long enough | El préstamo dura más que el dueño |
| `E0308` | mismatched types | Qué esperaba y qué encontró |
| `E0277` | the trait bound … is not satisfied | Qué tipo y qué trait |
| `E0004` | non-exhaustive patterns | Falta un caso en el `match` |
| `E0425` | cannot find value | Nombre mal escrito o fuera de alcance |
| `E0599` | no method named … found | Tipo equivocado. ¿Falta `.await` o abrir un `Option`? |

Orden para leer un error: primera línea, lugar (`-->`), marcas (`^^^` y `---`), ayuda (`help:`).

## Structs, enums y match

```rust
#[derive(Debug, Clone, PartialEq)]
struct Punto { x: i32, y: i32 }

impl Punto {
    fn nuevo(x: i32, y: i32) -> Punto { Punto { x, y } }
    fn suma(&self) -> i32 { self.x + self.y }
    fn mover(&mut self, dx: i32) { self.x += dx; }
}

enum Forma { Circulo(f64), Rectangulo { ancho: f64, alto: f64 } }

match forma {
    Forma::Circulo(radio) => radio * radio * 3.14,
    Forma::Rectangulo { ancho, alto } => ancho * alto,
}
```

## Option y Result

| Quiero | Uso |
|---|---|
| Tratar los dos casos | `match` |
| Solo el caso con valor | `if let Some(x) = opcion { … }` |
| Valor por defecto | `.unwrap_or(valor)` |
| Transformar lo de dentro | `.map(\|x\| …)` |
| De `Option` a `Result` | `.ok_or(error)` |
| De `Result` a `Option` | `.ok()` |
| Cambiar el tipo del error | `.map_err(\|e\| …)` |
| Salir de la función si falla | `?` |

`unwrap()` y `expect()`: solo en pruebas.

## Iteradores

```rust
lista.iter().map(|x| x * 2).collect::<Vec<_>>()
lista.iter().filter(|x| **x > 0).count()
lista.iter().find(|x| **x == 3)            // Option
lista.iter().any(|x| *x == 3)              // bool
lista.iter().sum::<i32>()
for (i, x) in lista.iter().enumerate() { … }
```

`iter()` presta para leer. `iter_mut()` presta para cambiar. `into_iter()` se queda con la lista.

## Async y Axum

```rust
#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Router::new()
        .route("/tareas", get(listar).post(crear))
        .route("/tareas/{id}", get(ver).delete(borrar))
        .with_state(Estado::default());
    let escucha = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(escucha, app).await
}
```

| Extractor | Saca |
|---|---|
| `Path(id): Path<u64>` | Parámetro de la ruta |
| `Query(q): Query<Filtro>` | Lo que va tras `?` |
| `State(estado): State<Estado>` | Estado compartido |
| `Json(dato): Json<Tipo>` | El cuerpo. **Siempre el último** |

Estado compartido: `Arc<Mutex<…>>`. `Arc` = varios dueños. `Mutex` = uno a la vez.

## Lista para revisar lo que hizo el agente

1. `cargo check`
2. `cargo clippy`
3. `cargo test`
4. `git diff`: lee todo lo que cambió
5. ¿`unwrap()` o `expect()` fuera de las pruebas?
6. ¿`clone()` sin motivo?
7. ¿Cambió pruebas que ya existían?
8. ¿Dependencias nuevas? ¿Versión correcta?
9. ¿Sintaxis de otra versión (`/:id`)?
10. ¿Lo entiendo todo? Lo que no, se pregunta
