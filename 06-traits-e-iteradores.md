# 6. Traits, genéricos, colecciones e iteradores

**Tiempo:** 6 horas (2 de lectura, 4 de práctica). **Ejercicio:** [ejercicios/05-traits-iteradores](ejercicios/05-traits-iteradores).

De traits y genéricos se ve **lo justo** para leer la documentación de Axum. De iteradores se ve más: los usarás a diario.

## Qué es un trait

Un **trait** es una lista de métodos que un tipo promete tener. Se parece a una interfaz.

```rust
trait Describir {
    fn describir(&self) -> String;
}

struct Libro { titulo: String }

impl Describir for Libro {
    fn describir(&self) -> String {
        format!("Libro: {}", self.titulo)
    }
}
```

Ya usaste traits sin saberlo: `Debug`, `Clone`, `PartialEq` y `Copy` lo son. `#[derive(...)]` escribe el `impl` por ti.

¿Para qué sirve? Para escribir código que funcione con cualquier tipo que cumpla la promesa. Una función que necesita
«algo que se pueda describir» no tiene que conocer `Libro`, ni `Pelicula`, ni lo que inventes mañana: le basta
con que implementen `Describir`. A diferencia de la herencia, aquí no hay una clase madre. Cada tipo dice por su cuenta
qué traits cumple, y puede cumplir muchos a la vez.

Un trait también puede traer métodos ya escritos, con un cuerpo por defecto. Quien lo implementa los recibe gratis.
Así funcionan los iteradores del próximo capítulo: se implementa un solo método, `next`, y se reciben decenas más.

Los que verás con Axum:

| Trait | Qué promete | Dónde aparece |
|---|---|---|
| `Display` | Tiene texto para personas (`{}`) | Mensajes de error |
| `From<A>` | Se puede crear a partir de un `A` | Conversión de errores con `?` |
| `Serialize`, `Deserialize` | Se convierte a JSON y desde JSON | serde (lección 8) |
| `IntoResponse` | Se convierte en una respuesta HTTP | Axum (lecciones 8 y 9) |
| `Send`, `Sync` | Se puede pasar o compartir entre hilos | Errores de async (lección 7) |

## Qué es un genérico

Una función genérica sirve para muchos tipos. Entre `< >` se nombra el tipo y se dice **qué debe cumplir**:

```rust
fn describir_todos<T: Describir>(cosas: &[T]) -> Vec<String> {
    cosas.iter().map(|c| c.describir()).collect()
}
```

Se lee: «para cualquier tipo `T` que cumpla `Describir`». Ya usaste tipos genéricos: `Vec<T>`, `Option<T>`, `Result<T, E>`.

A veces la condición va al final, con `where`. Es lo mismo:

```rust
fn mayor<T>(lista: &[T]) -> Option<T>
where
    T: PartialOrd + Copy,
```

`PartialOrd + Copy` significa que hacen falta las dos condiciones: que el tipo se pueda comparar con `<` y `>`, y que se copie solo.
Con `+` se suman condiciones. Si una firma de la documentación te parece ilegible, léela por partes:
primero el nombre, después qué recibe, qué devuelve y, por último, qué exige a cada tipo.

Con esto ya puedes leer firmas de la documentación. Escribir genéricos propios casi no hará falta en este curso.

Cuando un error diga «the trait bound ... is not satisfied», casi siempre significa esto: pasaste un tipo que no cumple
la condición escrita entre `< >` o en el `where`. La salida es implementar ese trait para tu tipo, muchas veces con un `derive`,
o pasar otro tipo.

## Colecciones

| Tipo | Qué es | Parecido a |
|---|---|---|
| `Vec<T>` | Lista ordenada que crece | `list`, array |
| `HashMap<K, V>` | Pares clave y valor | `dict`, array asociativo, objeto |
| `HashSet<T>` | Valores sin repetir | `set` |

```rust
use std::collections::HashMap;

let mut lista = vec![3, 1, 2];
lista.push(4);
let primero = lista.first();          // Option<&i32>: la lista puede estar vacía
let tercero = lista.get(2);           // Option<&i32>
let peligro = lista[10];              // panic: fuera de rango

let mut edades: HashMap<String, u32> = HashMap::new();
edades.insert(String::from("Ana"), 30);
let edad = edades.get("Ana");         // Option<&u32>
*edades.entry(String::from("Luz")).or_insert(0) += 1;
```

Fíjate: `get` devuelve `Option`. `lista[10]` detiene el programa si no existe. En un servidor, usa `get`.

Un detalle de `HashMap`: no guarda ningún orden. Si lo recorres en dos ejecuciones distintas, los pares pueden salir en otro orden.
Si necesitas orden por clave, existe `BTreeMap`, que se usa igual. Y la línea con `entry` hace en un paso
«busca a Luz; si no está, ponla con cero; luego súmale uno». Es la forma corta de contar apariciones.

<!-- capitulo -->

## Iteradores

Un iterador entrega elementos de uno en uno. Encima se encadenan pasos, y al final algo los **consume**:

```rust
let precios = vec![1500, 500, 1200];

let caros: Vec<u32> = precios
    .iter()                      // recorre prestando: entrega &u32
    .filter(|p| **p > 1000)      // se queda con algunos
    .map(|p| p * 2)              // transforma cada uno
    .collect();                  // junta el resultado en un Vec

let total: u32 = precios.iter().sum();
```

Si conoces `array_map` y `array_filter`, las listas por comprensión o `.map().filter()`, es la misma idea.
Diferencia: **no hace nada hasta que algo consume** (`collect`, `sum`, `count`, un `for`).

Aquí vuelve la lección 3. Hay tres formas de recorrer:

| Forma | Entrega | La colección, después |
|---|---|---|
| `.iter()` o `for x in &lista` | `&T`: prestado para leer | sigue igual |
| `.iter_mut()` o `for x in &mut lista` | `&mut T`: prestado para cambiar | sigue, cambiada |
| `.into_iter()` o `for x in lista` | `T`: el valor entero | **ya no existe**: se movió |

Los pasos más usados:

| Paso | Qué hace |
|---|---|
| `map`, `filter` | Transformar, elegir |
| `filter_map` | Transformar y descartar los `None` |
| `find`, `position` | El primero que cumple (un `Option`) |
| `any`, `all` | ¿Alguno cumple? ¿Todos cumplen? |
| `sum`, `count`, `max`, `min` | Reducir a un valor |
| `enumerate` | Añade la posición: `(0, x)`, `(1, y)` |
| `collect` | Juntar en un `Vec`, un `HashMap`, un `String`… |

`collect` necesita saber a qué tipo juntar. Se lo dices en la variable (`let v: Vec<u32> = …`) o en la firma de la función.
Y un truco muy útil: `collect` puede juntar una lista de `Result` en **un** `Result<Vec<T>, E>`. Si alguno falla, da ese error.

## El error típico del compilador

**Uno: `collect` sin tipo.**

```
error[E0283]: type annotations needed
  |
  |     let caros = precios.iter().filter(|p| **p > 1000).collect();
  |         ^^^^^                                          ------- type must be known at this point
  |
help: consider giving `caros` an explicit type
```

**Dos: el tipo no cumple el trait.**

```rust
struct Punto { x: i32 }
let p = Punto { x: 1 };
println!("{p:?}");
```

```
error[E0277]: `Punto` doesn't implement `Debug`
  |
  = help: the trait `Debug` is not implemented for `Punto`
  = note: add `#[derive(Debug)]` to `Punto` or manually `impl Debug for Punto`
```

`E0277` siempre dice lo mismo: «este tipo no cumple este trait». Busca dos nombres en el mensaje: **qué tipo** y **qué trait**.
Con eso sabes qué falta. Con Axum verás versiones largas de este error; se leen igual.

**Tres: usar la lista después de `into_iter()`.**

Es un `E0382` (valor movido), como en la lección 3. La nota dice
«`into_iter` takes ownership of the receiver». Casi siempre el arreglo es `.iter()`.

## Pídeselo al agente

> Tengo un Vec de structs Venta { producto: String, centavos: u32 }. Escribe una función que devuelva
> un HashMap con el total por producto. Recibe &[Venta]. Explícame por qué elegiste iter() o into_iter().

## Revisa lo que hizo

- `cargo check`, `cargo clippy`, `cargo test`. Clippy sabe mucho de iteradores: propone formas más cortas. Léelas.
- ¿Recibe `&[Venta]` o `Vec<Venta>`? Si solo lee, tiene que ser la primera.
- Busca `.clone()` dentro de un `map` o de un bucle. ¿Hace falta copiar cada elemento, o bastaba con prestar?
- Busca `.collect()` seguido de otro `.iter()`: junta una lista solo para volver a recorrerla. Sobra el paso del medio.
- ¿Hay índices (`lista[i]`) donde iría un iterador? El índice puede dar panic; el iterador no.
- ¿Inventó traits y genéricos que nadie pidió? Para un solo tipo, una función normal es mejor.

## Práctica

```
cargo test --manifest-path ejercicios/05-traits-iteradores/Cargo.toml
```

Diez retos. En los retos 5 a 9, sin `for`.

## Listo cuando…

- Las diez pruebas pasan.
- Lees `fn f<T: Display + Clone>(x: &[T])` en voz alta y con sentido.
- Eliges entre `iter()`, `iter_mut()` e `into_iter()` y dices por qué.

Siguiente: [7. Async con Tokio](07-async-tokio.md)
