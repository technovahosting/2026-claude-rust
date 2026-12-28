# Curso: Rust para servicios web con Axum, trabajando con un agente

**Versión web, más cómoda de leer:** <https://technovahosting.github.io/2026-claude-rust/>

Curso práctico en español para aprender **Rust** y construir con él un **servicio web** (una API)
con **Axum** y **Tokio**. Se trabaja junto a un **agente de IA** (Claude Code): tú decides y revisas,
el agente escribe parte del código y el compilador de Rust los vigila a los dos.

Es para quien ya programa en PHP, Python o JavaScript y nunca usó Rust. No se da nada por sabido de Rust.

## Leerlo como página

Abre `index.html` en el navegador: tiene todas las lecciones, **narración guiada** (te lee la página en voz alta),
música de fondo opcional, un temporizador de estudio y casillas de progreso. Funciona sin internet.

Cada lección está partida en **capítulos de unos 4 minutos**. Al final de cada capítulo hay un examen de tres
preguntas: el capítulo siguiente se abre cuando las aciertas todas. Si fallas, un botón te lleva a la parte que lo explica.

## Por qué aprender Rust ahora

- **Un solo archivo para desplegar.** Un servicio en Rust se compila a un programa único. No hay que instalar
  un intérprete en el servidor. La imagen de Docker queda pequeña.
- **Rápido y con poca memoria.** No tiene recolector de basura. El mismo servidor atiende más pedidos.
- **Los errores salen antes.** Olvidar un valor nulo, usar un dato desde dos hilos sin cuidado o dejar un error
  sin tratar no compila. Lo que en otros lenguajes falla en producción, aquí falla en tu pantalla.
- **Va muy bien con un agente.** Un agente escribe rápido y a veces se equivoca. El compilador de Rust es un
  revisor estricto que no se cansa: muchos errores del agente no llegan a compilar. Tu trabajo es entender
  el código y los mensajes. Eso es lo que enseña este curso.

## Dónde se usa

- En partes del núcleo de Linux, de Android y de Windows, y en el navegador Firefox.
- En servicios de nube y de red de empresas grandes (proxies, bases de datos, máquinas virtuales ligeras).
- En herramientas que quizá ya usas: `ripgrep`, `uv` y `ruff` (Python), Deno y parte de las herramientas de JavaScript.
- En servicios web y APIs, que es el camino de este curso: Axum es el marco web del equipo de Tokio.

## La idea en una frase

En Rust, **cada dato tiene un solo dueño** y los demás lo toman **prestado**. Esa regla es la que cuesta
(lección 3) y es la que da todo lo demás. Cuando la entiendes, el resto del curso es cuesta abajo.

```
tú pides → [agente] escribe → cargo check → cargo clippy → cargo test → tú lees y apruebas
                 ↑______________ el compilador devuelve el error ______________|
```

## Carga horaria

**60 horas en 8 semanas**: 7,5 horas por semana. Son unas 10 sesiones de 45 minutos, o 15 de 30 minutos.

De las 60 horas, **15 son de lectura y 45 de práctica**. Se aprende haciendo: tres horas con el teclado
por cada hora de lectura.

| Semana | Tema | Lectura | Práctica | Total |
|---|---|---|---|---|
| 1 | Instalar, cargo, variables y tipos (lecciones 1 y 2) | 2,5 h | 5 h | 7,5 h |
| 2 | Propiedad y préstamos (lección 3) | 2 h | 5,5 h | 7,5 h |
| 3 | Structs, enums, match, Option y Result (lecciones 4 y 5) | 2 h | 5,5 h | 7,5 h |
| 4 | Traits, genéricos, colecciones e iteradores (lección 6) y repaso | 2 h | 5,5 h | 7,5 h |
| 5 | Async con Tokio (lección 7) y comienzo de la API (lección 8) | 2 h | 5,5 h | 7,5 h |
| 6 | La API con Axum (lección 8), errores y pruebas (lección 9) | 2 h | 5,5 h | 7,5 h |
| 7 | Base de datos y despliegue (lección 10) y repaso | 2 h | 5,5 h | 7,5 h |
| 8 | Proyecto final | 0,5 h | 7 h | 7,5 h |
| | **Total** | **15 h** | **45 h** | **60 h** |

¿Es mucho? Rust tiene una subida más fuerte que otros lenguajes. Con menos de 40 horas casi nadie pasa de la
lección 3 con soltura. Con 60 horas bien usadas terminas con una API propia, probada y desplegada.
El plan día por día está en [ruta.md](ruta.md).

### Cómo estudiar para que rinda

- **Sesiones de 30 a 45 minutos**, con 5 minutos de descanso. Usa el botón «Estudiar» de la página.
- **Primero intenta, después mira.** Antes de ejecutar algo, di qué va a pasar. Antes de pedir ayuda al agente,
  lee el error entero.
- **Repaso de recuperación.** Cada sesión empieza con 5 minutos sin mirar nada: escribe de memoria lo de ayer.
  Lo que no salga, eso repasas. Las semanas 4 y 7 tienen un repaso más largo.
- **Más hacer que leer.** Cada lección tiene retos que se corrigen solos con `cargo test`.
- **Poco y seguido.** Cinco días de hora y media rinden más que un sábado de siete horas.

## Lecciones

| # | Lección | Qué aprendes | Tiempo |
|---|---|---|---|
| 1 | [Instalar Rust y cargo](01-instalar.md) | rustup, cargo, el primer programa y cómo trabajar con el agente | 3 h |
| 2 | [Variables y tipos](02-variables-y-tipos.md) | `let`, `mut`, números, textos, funciones, `if` y bucles | 4,5 h |
| 3 | [Propiedad y préstamos](03-propiedad-y-prestamos.md) | Dueño único, mover, prestar con `&` y `&mut`, vidas | 7,5 h |
| 4 | [Structs, enums y match](04-structs-enums-match.md) | Modelar datos y no olvidar ningún caso | 3,5 h |
| 5 | [Option, Result y ?](05-option-result.md) | Vivir sin `null` y sin excepciones | 4 h |
| 6 | [Traits e iteradores](06-traits-e-iteradores.md) | Traits, genéricos (lo justo), `Vec`, `HashMap` e iteradores | 6 h |
| 7 | [Async con Tokio](07-async-tokio.md) | `async`, `.await`, tareas y tiempo límite (lo justo) | 3,5 h |
| 8 | [Primera API con Axum](08-api-con-axum.md) | Rutas, extractores, estado compartido y JSON con serde | 7,5 h |
| 9 | [Errores y pruebas](09-errores-y-pruebas.md) | Un tipo de error para la API y pruebas sin abrir puertos | 4 h |
| 10 | [Base de datos y despliegue](10-datos-y-despliegue.md) | sqlx (breve), binario único e imagen Docker pequeña | 6 h |

Además: dos repasos (3 h) y el proyecto final (7,5 h). Suma: 60 horas.

Material de apoyo: [ruta.md](ruta.md) (plan semana a semana), [chuleta.md](chuleta.md) (todo en una página),
[recursos.md](recursos.md) (documentación oficial) y [progreso.md](progreso.md) (tu avance).

## Qué hay en el repositorio

| Carpeta o archivo | Qué es |
|---|---|
| `01-…md` a `10-…md` | Las lecciones |
| `ejercicios/` | Siete proyectos pequeños de cargo. Cada uno trae retos y sus pruebas |
| `ruta.md`, `chuleta.md`, `recursos.md`, `progreso.md` | Plan, resumen, enlaces y avance |
| `index.html` | Todo lo anterior en una sola página (se genera con `python generar_html.py`) |

## Versiones

Comprobadas en diciembre de 2026 en las páginas oficiales:

| Pieza | Versión |
|---|---|
| Rust estable | 1.100 (edición 2024) |
| axum | 0.8.9 |
| tokio | 1.54 |
| serde | 1.0 |
| sqlx | 0.9 |

Rust saca una versión estable cada seis semanas y no rompe el código anterior. Si lees esto más tarde,
mira la versión actual en [recursos.md](recursos.md).

## Empezar en 10 minutos

1. Instala Rust con la [lección 1](01-instalar.md).
2. Ejecuta el primer ejercicio:

```
cargo test --manifest-path ejercicios/01-tipos/Cargo.toml
```

Verás siete pruebas en rojo. Es lo esperado: cada una es un reto. Cuando las siete estén en verde, terminaste la lección 2.

## Estado

Primera versión (diciembre de 2026). El código de `ejercicios/` se escribió y se revisó a mano, pero en el equipo
donde se creó el curso no había Rust instalado: **falta compilarlo y probarlo**. Si un ejercicio no compila
tal como viene, es un error del curso: avisa en el repositorio.
