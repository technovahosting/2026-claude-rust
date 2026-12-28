# 5. Option, Result y el operador ?

**Tiempo:** 4 horas (1 de lectura, 3 de práctica). **Ejercicio:** [ejercicios/04-errores](ejercicios/04-errores).

## Qué es

Rust no tiene `null` ni excepciones. Tiene dos enums de la biblioteca estándar:

| Tipo | Variantes | Para qué |
|---|---|---|
| `Option<T>` | `Some(valor)` o `None` | Algo que puede no estar |
| `Result<T, E>` | `Ok(valor)` o `Err(error)` | Algo que puede fallar |

La diferencia con otros lenguajes: **está en el tipo**. Una función que devuelve `Option<u32>` no devuelve un número:
devuelve «quizá un número». No puedes usarlo sin decidir qué haces si no está. El compilador no te deja olvidarlo.

## Ejemplo mínimo

```rust
fn buscar_precio(codigo: &str) -> Option<u32> {
    match codigo {
        "pan" => Some(500),
        _ => None,
    }
}

match buscar_precio("pan") {
    Some(precio) => println!("cuesta {precio}"),
    None => println!("no existe"),
}

// Cuando solo importa un caso:
if let Some(precio) = buscar_precio("pan") {
    println!("cuesta {precio}");
}
```

`Result` es igual, con un error dentro:

```rust
let numero: Result<u32, std::num::ParseIntError> = "42".parse::<u32>();
```

## El operador `?`

Escribir un `match` por cada paso cansa. `?` hace esto: **si es `Ok`, saca el valor; si es `Err`, sale de la función devolviendo ese error.**

```rust
use std::num::ParseIntError;

fn sumar_textos(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let x = a.parse::<u32>()?;     // si falla, la función termina aquí con Err
    let y = b.parse::<u32>()?;
    Ok(x + y)
}
```

Se parece a una excepción que sube, con una diferencia grande: se ve en el código (cada `?`) y se ve en la firma (`Result`).
`?` también sirve con `Option`, en funciones que devuelven `Option`.

## Tu propio tipo de error

Para un programa real conviene un enum con todo lo que puede salir mal:

```rust
#[derive(Debug)]
enum ErrorPedido {
    CodigoDesconocido(String),
    CantidadInvalida(String),
}

fn leer_cantidad(texto: &str) -> Result<u32, ErrorPedido> {
    let n = texto
        .parse::<u32>()
        .map_err(|_| ErrorPedido::CantidadInvalida(texto.to_string()))?;
    Ok(n)
}
```

`map_err` cambia el error de un tipo a otro. `|_| ...` es una función anónima (una *closure*) que no usa su parámetro.

## Las herramientas de cada día

| Tengo | Quiero | Uso |
|---|---|---|
| `Option<T>` | El valor, o uno por defecto | `.unwrap_or(valor)` |
| `Option<T>` | Transformar lo de dentro | `.map(\|x\| ...)` |
| `Option<T>` | Un `Result` | `.ok_or(error)` |
| `Result<T, E>` | Cambiar el tipo del error | `.map_err(\|e\| ...)` |
| `Result<T, E>` | Un `Option`, sin el error | `.ok()` |
| Cualquiera | Salir si falla | `?` |

<!-- capitulo -->

## `unwrap()` y `expect()`

`unwrap()` dice: «dame el valor; si no está, **detén el programa**». Eso se llama *panic*.
En un servidor, un panic en medio de un pedido es un error 500 o una conexión cortada.

Reglas de este curso:

- En las **pruebas**, `unwrap()` y `expect("…")` están bien: si falla, queremos que la prueba se detenga.
- En el **código normal**, no. Se usa `?`, `match`, `unwrap_or` o `ok_or`.
- Hay una excepción honesta: algo que no puede fallar por construcción. Entonces se usa `expect("por qué no puede fallar")`,
  con el motivo escrito.

## El error típico del compilador

**Uno: usar un `Option` como si fuera el valor.**

```rust
let total = buscar_precio("pan") * 2;
```

```
error[E0369]: cannot multiply `Option<u32>` by `{integer}`
```

No es un número: es «quizá un número». Hay que abrirlo antes.

**Dos: `?` en una función que no devuelve `Result`.**

```rust
fn main() {
    let n = "42".parse::<u32>()?;
}
```

```
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n = "42".parse::<u32>()?;
  |                                ^ cannot use the `?` operator in a function that returns `()`
```

Léelo: `?` necesita a quién devolverle el error. El arreglo es cambiar la firma, no quitar el `?`.

**Tres: `?` con un error de otro tipo.**

```
error[E0277]: `?` couldn't convert the error to `ErrorPedido`
```

La función promete `ErrorPedido` y le llega un `ParseIntError`. Se arregla con `map_err`.
Más adelante verás otra forma: implementar `From` para que `?` convierta solo.

## Pídeselo al agente

> Escribe una función que reciba un texto como "12:30" y devuelva los minutos desde medianoche.
> Devuelve Result con un enum de errores propio: formato incorrecto, hora fuera de rango, minuto fuera de rango.
> Sin unwrap ni expect. Con pruebas para cada error.

## Revisa lo que hizo

- `cargo check`, `cargo clippy`, `cargo test`.
- Busca `unwrap(`, `expect(` y `panic!` fuera de las pruebas. Cada uno necesita un motivo o se cambia.
- Busca `unwrap_or_default()` y `.ok()` que **tiran el error sin avisar**. A veces está bien. Pregunta por cada uno.
- ¿El error es un `String`? Funciona, pero quien llama no puede distinguir casos. Pide un enum.
- ¿Hay una prueba por cada variante del error? Si falta una, pídela.
- ¿Usó bibliotecas como `anyhow` o `thiserror`? Son buenas y muy usadas. En este curso se aprende primero sin ellas.

## Práctica

```
cargo test --manifest-path ejercicios/04-errores/Cargo.toml
```

Cinco retos. El reto 4 es el importante: encadena cuatro pasos que pueden fallar.

## Listo cuando…

- Las pruebas pasan sin ningún `unwrap()` en tu código.
- Explicas qué hace `?` en una frase.
- Conviertes un `Option` en `Result` y al revés sin mirar la tabla.

Siguiente: [6. Traits e iteradores](06-traits-e-iteradores.md)
