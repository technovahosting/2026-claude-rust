# 1. Instalar Rust y cargo

**Tiempo:** 3 horas (1 de lectura, 2 de práctica). **Sale:** Rust instalado, un programa que corre y las reglas para tu agente.

## Qué es

Rust se instala con **rustup**. Rustup trae tres cosas:

| Pieza | Qué hace |
|---|---|
| `rustc` | El compilador. Casi nunca lo llamas tú |
| `cargo` | La herramienta de todos los días: crea proyectos, compila, prueba y baja bibliotecas |
| `rustup` | Instala y actualiza las dos anteriores |

Si vienes de otro lenguaje: `cargo` hace lo que hacen `composer`, `pip` o `npm`, y además compila y prueba.
Una biblioteca en Rust se llama **crate**. Se publican en crates.io.

## Instalar

1. Entra en [rustup.rs](https://rustup.rs/) y sigue las instrucciones de tu sistema.
2. En Windows, el instalador pide las herramientas de compilación de Microsoft. Acepta: sin ellas no enlaza.
   Los detalles están en la [página oficial de instalación](https://www.rust-lang.org/tools/install).
3. Cierra la terminal y abre otra.
4. Comprueba:

```
rustc --version
cargo --version
```

Debe salir un número de versión. Este curso se escribió con Rust 1.100. Una versión posterior también sirve.

Dos piezas más, que usarás siempre. Normalmente ya vienen instaladas:

```
rustup component add clippy rustfmt
```

En tu editor, instala la extensión **rust-analyzer**. Muestra los errores mientras escribes y los tipos de cada variable.

## Ejemplo mínimo

```
cargo new hola
cd hola
cargo run
```

Sale `Hello, world!`. Cargo creó esto:

```
hola/
  Cargo.toml     ← nombre, versión, edición y dependencias
  src/main.rs    ← el programa
```

`Cargo.toml`:

```toml
[package]
name = "hola"
version = "0.1.0"
edition = "2024"

[dependencies]
```

La **edición** es el «dialecto» del lenguaje. La actual es 2024. No es la versión del compilador:
un compilador nuevo entiende todas las ediciones.

`src/main.rs`:

```rust
fn main() {
    println!("Hello, world!");
}
```

`println!` lleva un signo de admiración porque es una **macro**, no una función. Por ahora, úsala igual que una función.

## Las órdenes de cada día

| Orden | Qué hace | Cuándo |
|---|---|---|
| `cargo check` | Revisa que compile, sin crear el programa. Es rápida | Todo el tiempo |
| `cargo run` | Compila y ejecuta | Para ver el resultado |
| `cargo test` | Compila y ejecuta las pruebas | Antes de dar algo por bueno |
| `cargo clippy` | Avisa de código dudoso o poco claro | Antes de dar algo por bueno |
| `cargo fmt` | Ordena el formato del código | Antes de guardar |
| `cargo add nombre` | Añade una biblioteca a `Cargo.toml` | Cuando haga falta |

La carpeta `target/` es donde cargo deja lo compilado. Pesa mucho y no se sube a git.

<!-- capitulo -->

## El error típico del compilador

Borra el punto y coma final o escribe mal un nombre. Por ejemplo:

```rust
fn main() {
    let nombre = "Ana";
    println!("Hola, {nombr}");
}
```

```
error[E0425]: cannot find value `nombr` in this scope
 --> src/main.rs:3:22
  |
3 |     println!("Hola, {nombr}");
  |                      ^^^^^ help: a local variable with a similar name exists: `nombre`
```

Cómo se lee **cualquier** error de Rust, siempre en este orden:

1. **La primera línea**: qué pasó y un código (`E0425`).
2. **La flecha `-->`**: archivo, línea y columna.
3. **El dibujo**: tu código con marcas `^^^` debajo del lugar exacto.
4. **`help:`**: una propuesta de arreglo. Suele ser buena, pero no siempre es la que conviene.

Si no lo entiendes: `rustc --explain E0425` muestra la explicación larga.
El texto exacto de los mensajes cambia un poco entre versiones. El código no cambia.

## Trabajar con el agente

En este curso trabajas con Claude Code. La forma de instalarlo cambia: compruébala en su
[documentación](https://code.claude.com/docs).

Crea una carpeta de práctica **fuera de este repositorio** y, dentro, un archivo `CLAUDE.md` con tus reglas.
El agente lo lee al empezar. Este texto sirve de base:

```
# Reglas de este proyecto

- Estoy aprendiendo Rust. Explica cada cosa nueva en una frase.
- Antes de decir que terminaste: cargo check, cargo clippy y cargo test. Muestra el resultado.
- No uses unwrap() ni expect() fuera de las pruebas.
- No pongas clone() solo para que compile. Si hace falta, di por qué.
- No añadas dependencias sin preguntar.
- Si te pido una explicación, no cambies archivos.
```

## Pídeselo al agente

> Crea un programa de consola en Rust que pida un nombre por teclado y salude. Sin dependencias.
> Explica cada línea que no sea obvia para alguien que viene de Python.

## Revisa lo que hizo

- Ejecuta tú `cargo check`, `cargo clippy` y `cargo test`. No te quedes con lo que diga el agente.
- ¿Hay algún `unwrap()`? Pregunta qué pasa si falla y qué otra forma hay.
- ¿Añadió algo a `[dependencies]`? No debía.
- ¿Entiendes cada línea? La que no, se la preguntas. Si la respuesta no convence, mira la biblioteca estándar.

## Práctica

1. Crea `hola`, cambia el texto y ejecútalo.
2. Provoca tres errores distintos (un nombre mal escrito, una comilla sin cerrar, un paréntesis de menos). Lee cada mensaje entero antes de arreglarlo.
3. Ejecuta `cargo fmt` con el código desordenado a propósito y mira qué cambió.
4. Escribe tu `CLAUDE.md` y haz el pedido de arriba.

## Listo cuando…

- `cargo --version` responde.
- Sabes para qué sirven `check`, `run`, `test` y `clippy` sin mirar la tabla.
- Puedes señalar, en un error, el código, el lugar y la ayuda.

Siguiente: [2. Variables y tipos](02-variables-y-tipos.md)
