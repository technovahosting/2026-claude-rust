# Curso de Rust con Axum — guía para Claude

Curso en español para aprender Rust y construir servicios web con Axum y Tokio, trabajando con un agente de IA.
Es para quien programa en PHP, Python o JavaScript y nunca usó Rust.

- Responder y escribir el contenido en español, con frases cortas y sin dar nada por sabido.
- **El repositorio es PÚBLICO.** No escribir datos personales, nombres de personas, correos, nombres de equipos
  ni rutas de un equipo concreto en ningún archivo, ni en los mensajes de commit.

## Cómo está hecho

| Fuente | Qué es |
|---|---|
| `README.md`, `01-…md` a `10-…md` | Inicio y lecciones (Markdown) |
| `ruta.md`, `chuleta.md`, `recursos.md`, `progreso.md` | Plan y carga horaria, resumen en una página, enlaces oficiales y casillas de avance |
| `ejercicios/NN-tema/` | Proyectos de cargo con retos (`todo!()`) y pruebas que los corrigen. `01` a `05` no tienen dependencias |
| `ejercicios/README.md` | Guía de los ejercicios. Es el comienzo de la página «Ejercicios» |
| `generar_html.py` | Plantilla, estilos y menú; une todo en `index.html` (un solo archivo generado: no se edita a mano) |
| `voz.js`, `narracion.js` | Narración guiada (atrás, pausa, adelante). Usa el audio grabado de `audio/` si existe y el texto no cambió; si no, la voz del navegador |
| `generar_audio.py`, `audio/` | Graba la narración con edge-tts (envía el texto de las lecciones a ese servicio). Voz `es-MX-DaliaNeural`. Si cambia un texto narrado: `python generar_audio.py` y subir `audio/` (caché en `.cache-voz/`, que no se sube) |
| `musica.js`, `musica/` | Música opcional: pistas libres (CC BY 4.0, ver `musica/CREDITOS.md`), música generada o YouTube |
| `estudio.js` | Temporizador de estudio (botón «Estudiar»): bloques de 25, 30 o 45 minutos |
| `capitulos.py`, `capitulos.js`, `examenes.json` | Capítulos de unos 5 minutos: cada lección se parte donde tenga `<!-- capitulo -->` (`leccion3`, `leccion3-2`…). Cada capítulo lleva arriba «Escuchar el capítulo» y «Música de fondo», y al final el examen de `examenes.json` (3 preguntas con `repaso`: título de la parte que lo explica). El siguiente capítulo no se abre hasta acertarlas todas. `capitulos.js` es el mismo archivo en todos los cursos |

## Reglas

- Capítulos: unos 5 minutos narrados cada uno (lo dice `generar_audio.py`). Si uno baja de 4, ampliar la explicación
  (ejemplos, comparaciones, errores comunes); si pasa de 6, agregar una marca `<!-- capitulo -->`
  antes de un `##` y escribir el examen del capítulo nuevo en `examenes.json`. Cada `repaso` debe ser el comienzo
  de un título de ese capítulo. Probar en Chrome sin ventana: candado, repaso al fallar, desbloqueo y audio grabado.
- Después de cambiar un `.md` o algo de `ejercicios/`: `python generar_html.py` y subir también `index.html`
  (`pip install -r requirements.txt` la primera vez). Añadir una página: agregarla a `PAGINAS`.
- La página viene de la misma plantilla que otros cursos (mismos guiones). Las claves de guardado del navegador
  empiezan con `rust-` (`rust-curso`, `rust-voz`, `rust-musica`, `rust-volumen`, `rust-estudio`, `rust-capitulos`): no cambiarlas, o se pierde el avance de quien estudia.
- Probar la página con Chrome sin ventana (`--headless=new --dump-dom`), en celular y en modo oscuro.
- `generar_audio.py` envía el texto a un servicio externo: ejecutarlo solo cuando cambie un texto narrado.
- Solo música con licencia libre en `musica/`.
- `target/` no se sube (está en `.gitignore`).

### Estructura de cada lección

Qué es · Ejemplo mínimo · El error típico del compilador (con el mensaje y cómo leerlo) · Pídeselo al agente ·
Revisa lo que hizo · Práctica · Listo cuando… Cada lección indica su tiempo (lectura y práctica).

### Carga horaria

60 horas en 8 semanas (15 de lectura, 45 de práctica). Las tablas están en `README.md` y en `ruta.md`.
Si cambia el tiempo de una lección, cambiar las dos tablas, la línea «Tiempo» de la lección y comprobar que la suma sigue dando 60.

### Código de Rust

- Las versiones se fijan en cada `Cargo.toml` y se listan en `README.md` y `recursos.md`. Comprobadas en diciembre de 2026:
  Rust 1.100 (edición 2024), axum 0.8.9, tokio 1.54, serde 1.0, sqlx 0.9.
- Antes de cambiar un ejemplo de axum, tokio o sqlx: leer la documentación de esa versión en docs.rs. No escribir de memoria.
  Lo que no se pueda confirmar se marca en el texto como «compruébalo en la documentación».
- axum 0.8: los parámetros de ruta son `/{id}` (no `/:id`) y se arranca con `axum::serve(escucha, app)`.
- En los ejercicios y ejemplos: nada de `unwrap()` ni `expect()` fuera de las pruebas, y ningún `clone()` sin motivo
  (si hace falta, un comentario dice por qué). Nada de `unsafe`.
- Después de cambiar algo de `ejercicios/`: en cada carpeta, `cargo check`, `cargo clippy` y `cargo test`.
  Con los retos sin resolver deben fallar solo las pruebas `reto_…`; en `07-api`, cuatro pasan y tres fallan.
- No añadir una carpeta de soluciones: los retos se corrigen con las pruebas.
- Los ejercicios son material de estudio: cortos y legibles. No añadir dependencias a `01`–`05`.
- Si cambia el número de retos o de pruebas de un ejercicio, actualizar `ejercicios/README.md` y `progreso.md`.

## Pendiente

- El curso se escribió en un equipo sin Rust instalado: **los ejercicios y los ejemplos de las lecciones no se compilaron**.
  Lo primero al retomarlo en un equipo con Rust: compilar y probar las siete carpetas, y resolver cada reto para confirmar
  que las pruebas se pueden pasar.
- Los mensajes de error citados en las lecciones se escribieron de memoria: compararlos con los de la versión actual del compilador.
- Lección 10: el ejemplo de sqlx con SQLite y las etiquetas de las imágenes de Docker están sin confirmar.

## Perfil del estudiante (`perfil.js`)

`perfil.js` es el mismo archivo en todos los cursos (cuántica, Docker, Agentes, Laravel, Next.js, Rust e inglés).
La primera vez pregunta nombre, correo y trato (masculino, femenino o neutro) y lo guarda **solo en el
navegador** (`localStorage` "cursos-perfil", compartido por todos los cursos del sitio); no se envía a ningún lado.
`capitulos.js` lo usa para hablar al estudiante por su nombre ("¡Capítulo aprobado, David!") y para el botón
"Mi progreso" (resumen para copiar o enviar al correo o por WhatsApp). La narración grabada no dice el nombre:
es la misma para todos. Si se cambia `perfil.js`, copiarlo igual a todos los cursos.
