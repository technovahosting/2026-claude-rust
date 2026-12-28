# 2. Variables y tipos

**Tiempo:** 4,5 horas (1,5 de lectura, 3 de práctica). **Ejercicio:** [ejercicios/01-tipos](ejercicios/01-tipos).

## Qué es

En Rust, cada valor tiene un **tipo** y el compilador lo conoce antes de ejecutar. No cambia nunca.
Casi siempre el compilador lo deduce solo. A veces hay que escribirlo.

Tres diferencias con PHP, Python y JavaScript:

1. Una variable **no se puede cambiar** si no lo pides con `mut`.
2. Rust **no convierte tipos por su cuenta**. Un entero y un decimal no se suman sin convertir uno.
3. No existe `null`. La ausencia de valor se ve en la lección 5.

## Ejemplo mínimo

```rust
fn main() {
    let edad = 30;              // no cambia. El compilador deduce i32
    let mut puntos = 0;         // con mut, sí cambia
    puntos += 10;

    let precio: f64 = 19.99;    // el tipo se puede escribir
    let activo = true;          // bool
    let inicial = 'A';          // char: un solo carácter, comillas simples

    println!("{edad} {puntos} {precio} {activo} {inicial}");
}
```

## Los tipos que vas a usar

| Tipo | Qué es | Ejemplo |
|---|---|---|
| `i32` | Entero con signo. El entero por defecto | `-5`, `42` |
| `u32`, `u64` | Entero sin signo (no admite negativos) | `7` |
| `usize` | Entero para tamaños y posiciones | `lista.len()` |
| `f64` | Decimal | `3.14` |
| `bool` | Verdadero o falso | `true` |
| `char` | Un carácter | `'ñ'` |
| `&str` | Texto prestado, que solo se mira | `"hola"` |
| `String` | Texto propio, que puede crecer | `String::from("hola")` |
| `(i32, bool)` | Tupla: varios valores juntos | `(3, true)` |
| `[i32; 3]` | Arreglo de tamaño fijo | `[1, 2, 3]` |
| `Vec<i32>` | Lista que crece | `vec![1, 2, 3]` |

Hay **dos tipos de texto**. Es lo primero que sorprende. Por ahora basta esto:
`"hola"` es un `&str`. Para guardar un texto y cambiarlo se usa `String`. De `&str` a `String`: `.to_string()`.
La lección 3 explica por qué hay dos.

## Funciones

```rust
fn sumar(a: i32, b: i32) -> i32 {
    a + b
}
```

- Los tipos de los parámetros y del resultado **siempre se escriben**.
- La última línea **sin punto y coma** es el valor que se devuelve. Con punto y coma, no devuelve nada.
- `return` existe, pero se usa solo para salir antes.

## `if` y bucles

`if` es una expresión: da un valor.

```rust
let tamano = if edad >= 18 { "adulto" } else { "menor" };

for i in 1..=3 {            // 1, 2 y 3. Con 1..3 serían 1 y 2
    println!("{i}");
}

let mut n = 0;
while n < 3 {
    n += 1;
}
```

La condición del `if` no lleva paréntesis y **tiene que ser un `bool`**. `if lista` o `if numero` no compilan.

<!-- capitulo -->

## El error típico del compilador

**Uno: cambiar algo que no es `mut`.**

```rust
let puntos = 0;
puntos = 10;
```

```
error[E0384]: cannot assign twice to immutable variable `puntos`
 --> src/main.rs:3:5
  |
2 |     let puntos = 0;
  |         ------ first assignment to `puntos`
3 |     puntos = 10;
  |     ^^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut puntos = 0;
  |         +++
```

Léelo: la marca `------` muestra dónde nació la variable; la marca `^^^` muestra dónde falla. La ayuda propone `mut`.
Antes de aceptarla, pregúntate: ¿de verdad tiene que cambiar?

**Dos: mezclar tipos.**

```rust
let cantidad = 3;
let precio = 2.5;
let total = cantidad * precio;
```

```
error[E0277]: cannot multiply `{integer}` by `{float}`
```

El arreglo es convertir a mano: `f64::from(cantidad) * precio`. Rust te obliga a decir qué conversión quieres.

**Tres: el punto y coma que sobra.**

```rust
fn doble(n: i32) -> i32 {
    n * 2;
}
```

```
error[E0308]: mismatched types
  |
1 | fn doble(n: i32) -> i32 {
  |    -----            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     n * 2;
  |          - help: remove this semicolon to return this value
```

`()` se lee «nada». La función prometió un `i32` y, con el punto y coma, no devuelve nada.
`E0308` (tipos que no coinciden) es el error que más verás. Siempre dice qué esperaba y qué encontró.

## Pídeselo al agente

> En ejercicios/01-tipos, no resuelvas nada. Explícame el reto 5 con un ejemplo distinto
> y dime qué significa `&'static str` en una frase.

Fíjate en el pedido: **le pides que explique, no que resuelva**. Los retos son tuyos.

## Revisa lo que hizo

- ¿Cambió algún archivo? No debía. Míralo con `git status` o `git diff`.
- Si en otro pedido escribe código: `cargo check`, `cargo clippy`, `cargo test`.
- ¿Puso `mut` en variables que no cambian? El compilador avisa con «variable does not need to be mutable».
- ¿Convirtió con `as` (por ejemplo `x as u8`)? `as` puede cortar el número sin avisar. Pregunta si sirve `from` o `try_from`.

## Práctica

```
cargo test --manifest-path ejercicios/01-tipos/Cargo.toml
```

Resuelve los siete retos. Uno por uno: cambia un `todo!()`, ejecuta, lee.
Después, sin mirar, escribe en un proyecto nuevo una función que diga si un año es bisiesto, con sus pruebas.

## Listo cuando…

- Las siete pruebas pasan.
- Explicas la diferencia entre `let` y `let mut`, y entre `1..3` y `1..=3`.
- Lees un `E0308` y dices qué tipo esperaba y cuál encontró.

Siguiente: [3. Propiedad y préstamos](03-propiedad-y-prestamos.md)
