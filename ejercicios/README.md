# Ejercicios

Siete proyectos pequeños de cargo. Cada uno trae **retos** y las **pruebas** que los corrigen.

## Cómo se usan

1. Abre `src/lib.rs` del ejercicio. Cada reto es una función con `todo!()` dentro.
2. Cambia un `todo!()` por tu código.
3. Ejecuta las pruebas desde la carpeta del curso:

```
cargo test --manifest-path ejercicios/01-tipos/Cargo.toml
```

4. Lee el resultado. `ok` es reto resuelto. `FAILED` es reto pendiente o con un error.
5. Repite con el siguiente.

Al principio todas las pruebas de los retos fallan con el mensaje `not yet implemented`. Es lo esperado: eso hace `todo!()`.
También verás avisos de «unused variable». Desaparecen cuando uses cada parámetro.

Para ejecutar una sola prueba, añade parte de su nombre:

```
cargo test --manifest-path ejercicios/01-tipos/Cargo.toml reto_3
```

## Los siete

| Carpeta | Lección | Retos | ¿Necesita internet? |
|---|---|---|---|
| `01-tipos` | 2. Variables y tipos | 7 | No |
| `02-propiedad` | 3. Propiedad y préstamos | 8 | No |
| `03-structs-enums` | 4. Structs, enums y match | 8 | No |
| `04-errores` | 5. Option, Result y ? | 5 | No |
| `05-traits-iteradores` | 6. Traits e iteradores | 10 | No |
| `06-async` | 7. Async con Tokio | 4 | Sí, la primera vez (descarga Tokio) |
| `07-api` | 8 y 9. La API con Axum | 3 | Sí, la primera vez (descarga Axum) |

`07-api` es distinto: es una API que ya funciona. Cuatro pruebas pasan y tres fallan. Las tres que fallan son los retos.
Para verla andar: `cargo run --manifest-path ejercicios/07-api/Cargo.toml` y abre `http://127.0.0.1:3000/salud`.

## Reglas

- No cambies las pruebas ni las firmas de las funciones. Si una prueba parece estar mal, primero duda de tu código.
- Resuélvelos tú. Al agente se le pide que **explique**, no que resuelva.
- Antes de pasar al siguiente ejercicio: `cargo clippy` sin avisos.
- No hay carpeta de soluciones. La solución es correcta cuando las pruebas pasan y puedes explicar cada línea.

## Para repasar

Los repasos de las semanas 4 y 7 piden resolver un ejercicio otra vez, de memoria.
Para dejarlo como al principio: `git checkout -- ejercicios/02-propiedad` (con cuidado: borra tus cambios en esa carpeta).

## Estado

Las versiones de las dependencias están fijadas en cada `Cargo.toml`. Este código todavía no se compiló en el equipo
donde se escribió el curso (no tenía Rust). Si algo no compila tal como viene, es un error del curso.
