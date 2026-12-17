# Recursos

Documentación oficial y gratuita. Casi toda está en inglés. Los mensajes del compilador también:
conviene acostumbrarse.

## Para aprender el lenguaje

| Recurso | Qué es | Cuándo usarlo |
|---|---|---|
| [The Rust Programming Language](https://doc.rust-lang.org/book/) | «El libro». La explicación oficial, de principio a fin | Capítulo 4 junto con la lección 3. Capítulos 5, 6 y 9 con las lecciones 4 y 5 |
| [Rustlings](https://github.com/rust-lang/rustlings) | Ejercicios cortos que se corrigen solos | Práctica extra en las semanas 1 a 4 |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) | Ejemplos cortos, tema por tema | Cuando quieras ver cómo se escribe algo |
| [Biblioteca estándar](https://doc.rust-lang.org/std/) | Todos los tipos y métodos: `String`, `Vec`, `Option`, `Result`, `Iterator` | A diario. Busca el tipo y lee sus métodos |
| [Índice de errores](https://doc.rust-lang.org/error_codes/error-index.html) | La explicación de cada código, como `E0382` | Cada vez que un error no se entienda. También con `rustc --explain E0382` |
| [Guía de ediciones](https://doc.rust-lang.org/edition-guide/) | Qué es una edición y qué cambia en cada una | Si ves código antiguo con otra edición |

## Para instalar

| Recurso | Qué es |
|---|---|
| [rustup.rs](https://rustup.rs/) | El instalador oficial |
| [Instalar Rust](https://www.rust-lang.org/tools/install) | La página oficial de instalación, con notas para Windows |
| [El libro de cargo](https://doc.rust-lang.org/cargo/) | Todo sobre `cargo` y `Cargo.toml` |
| [Clippy](https://doc.rust-lang.org/clippy/) | El revisor de estilo y errores comunes |
| [Blog de Rust](https://blog.rust-lang.org/) | Anuncia cada versión estable |

## Para el servicio web

| Recurso | Qué es |
|---|---|
| [axum en docs.rs](https://docs.rs/axum/latest/axum/) | La documentación de Axum. Empieza por la portada: tiene un ejemplo de cada pieza |
| [Extractores de axum](https://docs.rs/axum/latest/axum/extract/index.html) | Cómo recibir ruta, consulta, JSON y estado |
| [Ejemplos de axum](https://github.com/tokio-rs/axum/tree/main/examples) | Proyectos pequeños y completos: pruebas, base de datos, errores |
| [Tutorial de Tokio](https://tokio.rs/tokio/tutorial) | La mejor explicación de `async` en Rust |
| [tokio en docs.rs](https://docs.rs/tokio/latest/tokio/) | La documentación de Tokio y la lista de sus `features` |
| [serde](https://serde.rs/) | Convertir entre structs y JSON |
| [sqlx en docs.rs](https://docs.rs/sqlx/latest/sqlx/) | Base de datos asíncrona. Mira también su [repositorio](https://github.com/launchbadge/sqlx) |
| [crates.io](https://crates.io/) | El registro de bibliotecas. Aquí se ve la última versión de cada una |

## Para trabajar con el agente

| Recurso | Qué es |
|---|---|
| [Documentación de Claude Code](https://code.claude.com/docs) | Cómo instalarlo y usarlo. Compruébalo ahí: cambia con frecuencia |

## Cómo leer docs.rs

1. Arriba a la izquierda está la **versión**. Comprueba que es la misma de tu `Cargo.toml`.
2. Cada función muestra su **firma**. Léela como en la lección 3: qué toma prestado, qué se queda, qué devuelve.
3. Casi todo tiene un **ejemplo**. Cópialo a un proyecto vacío y hazlo andar antes de adaptarlo.

## Versiones comprobadas para este curso

| Pieza | Versión | Dónde se comprobó |
|---|---|---|
| Rust estable | 1.100.1 (27 de noviembre de 2026) | blog.rust-lang.org |
| Edición | 2024 (la que pone `cargo new`) | doc.rust-lang.org/cargo/reference/manifest.html |
| axum | 0.8.9 | docs.rs/axum y crates.io |
| tokio | 1.54.2 | docs.rs/tokio |
| serde | 1.0.230 | crates.io |
| serde_json | 1.0.157 | crates.io |
| tower | 0.5.3 | crates.io |
| http-body-util | 0.1.5 | crates.io |
| sqlx | 0.9.1 | docs.rs/sqlx y crates.io |

Un agente puede recordar versiones viejas. Si te propone `axum = "0.7"` o rutas como `/tareas/:id`,
está usando la sintaxis anterior: en axum 0.8 se escribe `/tareas/{id}`.
