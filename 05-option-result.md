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

Piensa en un `Option` como una caja cerrada: puede tener algo dentro o estar vacía, y para saberlo tienes que abrirla.
En otros lenguajes, una variable que dice ser un usuario puede valer `null` sin aviso, y el programa se cae lejos
de donde nació el problema. En Rust, si un dato puede faltar, el tipo lo dice, y quien lo usa tiene que abrir la caja.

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

`if let` es un `match` de un solo caso: si el valor encaja con el patrón, entra; si no, sigue de largo.

`Result` es igual, con un error dentro:

```rust
let numero: Result<u32, std::num::ParseIntError> = "42".parse::<u32>();
```

`parse` devuelve un `Result` porque el texto puede no ser un número: `"hola".parse::<u32>()` da `Err`.
La parte `::<u32>` le dice a `parse` qué tipo quieres obtener; por su forma la llaman *turbofish*.
También vale escribir el tipo solo en la variable y dejar que el compilador lo deduzca.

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

Lee cada `?` como una salida posible. En `sumar_textos` hay dos: si `a` no es un número, la función termina
en la primera línea y `b` ni se mira. Así el camino feliz se lee de corrido, de arriba abajo,
y los errores suben solos a quien llamó, que decide qué hacer con ellos.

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

¿Por qué un enum y no un texto? Con `Result<u32, String>`, quien llama recibe una frase y solo puede mostrarla.
Con un enum, puede decidir: una cantidad inválida se le vuelve a pedir al usuario; un código desconocido se busca en otra lista.
Además, el `match` sobre el error obliga a tratar cada caso, y si mañana agregas una variante,
el compilador te lleva a cada lugar que hay que revisar.

## Las herramientas de cada día

| Tengo | Quiero | Uso |
|---|---|---|
| `Option<T>` | El valor, o uno por defecto | `.unwrap_or(valor)` |
| `Option<T>` | Transformar lo de dentro | `.map(\|x\| ...)` |
| `Option<T>` | Un `Result` | `.ok_or(error)` |
| `Result<T, E>` | Cambiar el tipo del error | `.map_err(\|e\| ...)` |
| `Result<T, E>` | Un `Option`, sin el error | `.ok()` |
| Cualquiera | Salir si falla | `?` |

No hace falta memorizar la tabla. Lo importante es la idea: casi siempre hay un método que hace en una línea
lo que harías con un `match`. Si escribes un `match` que solo transforma o reemplaza un valor, pregunta si hay
un método para eso. Clippy suele avisarte cuando lo encuentra.

<!-- capitulo -->

## `unwrap()` y `expect()`

`unwrap()` dice: «dame el valor; si no está, **detén el programa**». Eso se llama *panic*.
En un servidor, un panic en medio de un pedido es un error 500 o una conexión cortada.

Reglas de este curso:

- En las **pruebas**, `unwrap()` y `expect("…")` están bien: si falla, queremos que la prueba se detenga.
- En el **código normal**, no. Se usa `?`, `match`, `unwrap_or` o `ok_or`.
- Hay una excepción honesta: algo que no puede fallar por construcción. Entonces se usa `expect("por qué no puede fallar")`,
  con el motivo escrito.

La diferencia entre los dos es el mensaje. `unwrap()` sobre un `None` dice algo genérico,
«called `Option::unwrap()` on a `None` value», y te deja adivinando. `expect("la configuración ya se validó al arrancar")`
dice qué suposición se rompió: si alguna vez se cae, el mensaje te lleva directo al motivo.

Un panic no es lo mismo que un error. Un `Err` es algo que puede pasar y que el programa sabe manejar:
un dato mal escrito, un archivo que no está. Un panic es un fallo del programa: algo que, según quien lo escribió, no debía pasar nunca.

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

Fíjate en lo que tienen en común los tres errores: el compilador te obliga a decidir qué pasa cuando algo falta o falla.
Parece trabajo extra, y al principio lo es. A cambio, cuando el programa compila, ya pensaste en cada caso.
En PHP o JavaScript ese caso aparece el día que lo encuentra un usuario.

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

Un truco para revisar rápido: busca con el editor el texto `unwrap` en toda la carpeta `src`. Cada resultado fuera de las pruebas
merece una pregunta. Lo mismo con `.ok()`: convierte un error en `None`, y el motivo del fallo se pierde para siempre.
A veces es justo lo que se quiere, por ejemplo cuando solo importa si algo funcionó; pero tiene que ser una decisión, no un descuido.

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
