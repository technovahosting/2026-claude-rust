# Ruta: 60 horas en 8 semanas

Cada semana son **7,5 horas**: cinco días de hora y media, en dos sesiones de 45 minutos (o tres de 30).
Si tienes menos tiempo, alarga el curso: no recortes la práctica.

## Cómo es una sesión

1. **5 minutos de recuperación.** Hoja en blanco, sin mirar nada. Escribe lo que recuerdes de la sesión anterior:
   una regla, un ejemplo, un mensaje de error. Lo que no salga es lo primero que repasas.
2. **30 a 40 minutos de trabajo.** Una sola meta, pequeña y escrita («pasar los retos 4 y 5»).
3. **Una frase de cierre.** Di en voz alta qué aprendiste. Anótala en [progreso.md](progreso.md).

Regla de oro: **primero predice, después ejecuta.** Antes de `cargo check`, di si va a compilar y por qué.

## Horas por semana

| Semana | Qué toca | Lectura | Práctica | Total |
|---|---|---|---|---|
| 1 | Lección 1 (3 h) y lección 2 (4,5 h) | 2,5 h | 5 h | 7,5 h |
| 2 | Lección 3 (7,5 h) | 2 h | 5,5 h | 7,5 h |
| 3 | Lección 4 (3,5 h) y lección 5 (4 h) | 2 h | 5,5 h | 7,5 h |
| 4 | Lección 6 (6 h) y repaso 1 (1,5 h) | 2 h | 5,5 h | 7,5 h |
| 5 | Lección 7 (3,5 h) y primera mitad de la lección 8 (4 h) | 2 h | 5,5 h | 7,5 h |
| 6 | Segunda mitad de la lección 8 (3,5 h) y lección 9 (4 h) | 2 h | 5,5 h | 7,5 h |
| 7 | Lección 10 (6 h) y repaso 2 (1,5 h) | 2 h | 5,5 h | 7,5 h |
| 8 | Proyecto final (7,5 h) | 0,5 h | 7 h | 7,5 h |
| | **Total** | **15 h** | **45 h** | **60 h** |

## Tiempo de cada lección

| Lección | Lectura | Práctica | Total |
|---|---|---|---|
| 1. Instalar Rust y cargo | 1 h | 2 h | 3 h |
| 2. Variables y tipos | 1,5 h | 3 h | 4,5 h |
| 3. Propiedad y préstamos | 2 h | 5,5 h | 7,5 h |
| 4. Structs, enums y match | 1 h | 2,5 h | 3,5 h |
| 5. Option, Result y ? | 1 h | 3 h | 4 h |
| 6. Traits e iteradores | 2 h | 4 h | 6 h |
| 7. Async con Tokio | 1 h | 2,5 h | 3,5 h |
| 8. Primera API con Axum | 2 h | 5,5 h | 7,5 h |
| 9. Errores y pruebas | 1 h | 3 h | 4 h |
| 10. Base de datos y despliegue | 2 h | 4 h | 6 h |
| Repasos 1 y 2 | — | 3 h | 3 h |
| Proyecto final | 0,5 h | 7 h | 7,5 h |
| **Total** | **15 h** | **45 h** | **60 h** |

## Semana 1 — Arrancar

- Día 1: instala Rust (lección 1). `cargo new`, `cargo run`, `cargo check`.
- Día 2: prepara Claude Code en tu carpeta de práctica y escribe sus reglas. Primer pedido al agente.
- Día 3: lee la lección 2. Retos 1 a 3 de `ejercicios/01-tipos`.
- Día 4: retos 4 a 7. Provoca a propósito los tres errores de la lección y léelos enteros.
- Día 5: repite de memoria, en un proyecto nuevo, tres de los retos. Sin mirar.

## Semana 2 — Propiedad y préstamos

La semana más importante. No la acortes.

- Día 1: lee «mover» y «copiar». Escribe los ejemplos a mano. No copies y pegues.
- Día 2: lee «prestar». Retos 1 a 4 de `ejercicios/02-propiedad`.
- Día 3: retos 5 a 8. Lee «vidas».
- Día 4: los seis programas rotos de la lección: predice el error, compila y arregla.
- Día 5: explica en voz alta las tres reglas, sin mirar. Pide al agente un programa y busca sus `clone()`.

## Semana 3 — Modelar datos y tratar errores

- Días 1 y 2: lección 4 y `ejercicios/03-structs-enums`.
- Días 3 y 4: lección 5 y `ejercicios/04-errores`.
- Día 5: une las dos: un `enum` de errores propio para un programa tuyo.

## Semana 4 — Traits, colecciones e iteradores

- Días 1 a 4: lección 6 y `ejercicios/05-traits-iteradores`.
- Día 5: **repaso 1** (1,5 h). Borra tus soluciones de `02-propiedad` y resuélvelo otra vez, con reloj.
  Lo que te cueste, vuelve a leerlo en la lección 3.

## Semana 5 — Async y la primera ruta

- Días 1 y 2: lección 7 y `ejercicios/06-async`.
- Días 3 a 5: primera mitad de la lección 8. Servidor en marcha, una ruta, un extractor. Lee `ejercicios/07-api` entero.

## Semana 6 — La API completa

- Días 1 y 2: estado compartido y JSON. Retos 1 y 2 de `ejercicios/07-api`.
- Días 3 a 5: lección 9. Reto 3. Añade un error nuevo y su prueba.

## Semana 7 — Guardar y desplegar

- Días 1 y 2: sqlx con SQLite. Una tabla, guardar y leer.
- Días 3 y 4: compilar para producción y armar la imagen Docker.
- Día 5: **repaso 2** (1,5 h). En una carpeta vacía, sin mirar, levanta una API con dos rutas y una prueba.

## Semana 8 — Proyecto final

Una API pequeña y tuya. Por ejemplo: gastos, turnos, inventario o notas.

Requisitos:

1. Al menos cuatro rutas, con crear, leer, cambiar y borrar.
2. Un tipo de error propio con `IntoResponse`. Ningún `unwrap()` fuera de las pruebas.
3. Pruebas para el caso bueno y para cada error.
4. Datos en una base de datos con sqlx.
5. `cargo clippy` sin avisos y una imagen Docker que arranca.
6. Un párrafo: qué hizo el agente, qué corregiste tú y por qué.

Trabaja con el agente, pero cada archivo lo lees y lo apruebas tú.

## Si te atrasas

- Lo que no se recorta: lección 3, lección 5 y lección 8.
- Lo que se puede dejar para después: genéricos propios (lección 6), sqlx y Docker (lección 10).
- Si llevas más de 20 minutos con el mismo error: léelo en voz alta, busca su código con `rustc --explain`,
  y recién entonces pregunta al agente. Pídele que **explique**, no que lo arregle.
