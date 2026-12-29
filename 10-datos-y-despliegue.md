# 10. Base de datos y despliegue

**Tiempo:** 6 horas (2 de lectura, 4 de práctica). No tiene carpeta de ejercicios: se trabaja sobre tu copia de `ejercicios/07-api`.

Esta lección toca bibliotecas y herramientas que cambian más rápido que el lenguaje. Lo que no se pudo comprobar
al escribir el curso está marcado con **«compruébalo en la documentación»**. Tómalo en serio: es parte del oficio.

## Parte 1: base de datos con sqlx (breve)

### Qué es

**sqlx** es una biblioteca para hablar con una base de datos desde código `async`. No es un ORM: **tú escribes el SQL**.

Que no sea un ORM significa que no hay clases que se conviertan solas en tablas: ves exactamente qué SQL se ejecuta.
Sirve para PostgreSQL, MySQL y SQLite. Aquí se usa SQLite porque no hay que instalar ningún servidor: la base es un archivo.

Un **pool** es un grupo de conexiones abiertas que se reutilizan. Abrir una conexión a la base cuesta tiempo.
Con un pool, cada pedido toma una conexión libre, la usa y la devuelve, en vez de abrir y cerrar una cada vez.
`max_connections(5)` pone el límite: si llegan más pedidos a la vez, esperan su turno.

### Ejemplo mínimo

`Cargo.toml` (sqlx 0.9; los nombres de las `features` están comprobados en su documentación):

```toml
sqlx = { version = "0.9", features = ["runtime-tokio", "sqlite"] }
```

El modo de trabajo, comprobado en la documentación oficial, es este: se crea un **pool** de conexiones,
se escribe la consulta con `sqlx::query` o `sqlx::query_as`, se pasan los valores con `.bind(...)`
y se ejecuta con `.execute`, `.fetch_one` o `.fetch_all`:

```rust
use sqlx::sqlite::SqlitePoolOptions;

let pool = SqlitePoolOptions::new()
    .max_connections(5)
    .connect("sqlite:tareas.db?mode=rwc")
    .await?;

sqlx::query(
    "CREATE TABLE IF NOT EXISTS tareas (
        id INTEGER PRIMARY KEY,
        titulo TEXT NOT NULL,
        hecha INTEGER NOT NULL DEFAULT 0
    )",
)
.execute(&pool)
.await?;

// Guardar: el valor va con bind, nunca pegado dentro del texto del SQL.
let (id,): (i64,) = sqlx::query_as("INSERT INTO tareas (titulo) VALUES (?) RETURNING id")
    .bind("regar")
    .fetch_one(&pool)
    .await?;

// Leer: cada fila sale como una tupla con los tipos indicados.
let filas: Vec<(i64, String, bool)> = sqlx::query_as("SELECT id, titulo, hecha FROM tareas")
    .fetch_all(&pool)
    .await?;
```

**Compruébalo en la documentación** de sqlx 0.9 antes de darlo por bueno: el nombre `SqlitePoolOptions`,
el texto de conexión de SQLite (`sqlite:archivo.db?mode=rwc`) y la forma de leer filas a un struct propio
(`#[derive(sqlx::FromRow)]`) vienen de versiones anteriores y pueden haber cambiado. El ejemplo oficial usa PostgreSQL.

### Tres ideas que no cambian

1. **`.bind()` siempre.** Nunca armes el SQL con `format!` y datos del usuario: es una inyección de SQL. Con `bind`, el dato viaja aparte.
2. **El pool va en el estado.** Sustituye al `Arc<Mutex<…>>` de la lección 8. El pool ya se puede clonar y compartir: no necesita `Mutex`.
3. **Los errores, con `From`.** Un `impl From<sqlx::Error> for ErrorApi` permite usar `?` en los manejadores. Responde 500 y guarda el detalle en el registro.

Un ejemplo de por qué importa `bind`. Si armaras la consulta con `format!` y alguien enviara como título
`x'); DELETE FROM tareas; --`, ese texto pasaría a ser parte del SQL y se ejecutaría. Con `bind`, la base recibe
la consulta por un lado y el dato por otro: el dato nunca se ejecuta como código, diga lo que diga.

```rust
#[derive(Clone)]
struct Estado {
    pool: sqlx::SqlitePool,
}

impl From<sqlx::Error> for ErrorApi {
    fn from(error: sqlx::Error) -> Self {
        ErrorApi::Interno(error.to_string())
    }
}
```

sqlx tiene además macros (`query!`, `query_as!`) que **comprueban el SQL al compilar** contra una base de datos real,
y un sistema de migraciones. Son su mayor ventaja. Déjalas para después del curso.

### El error típico del compilador

```
error[E0277]: the trait bound `Tarea: Encode<'_, Sqlite>` is not satisfied
```

Pasaste a `.bind()` un tipo que sqlx no sabe guardar. Otra vez `E0277`: busca qué tipo y qué trait. Se pasa campo por campo.

Y uno que no es del compilador: al ejecutar, un error de «tabla no encontrada» o de columna mal escrita.
Con `sqlx::query` el SQL es un texto: sus errores salen **al ejecutar**, no al compilar. Por eso hacen falta pruebas.

Una prueba que crea la tabla, guarda una tarea y la vuelve a leer recorre todas las consultas en un segundo.
Si escribiste mal una columna, falla ahí y no frente a un usuario. Es la red de seguridad que el compilador
no puede darte cuando el SQL es un texto.

<!-- capitulo -->

## Parte 2: despliegue

### Binario único

```
cargo build --release
```

Deja un solo archivo ejecutable en `target/release/` con el nombre del proyecto. Lleva dentro tu código y todas las bibliotecas.
En el servidor no hace falta instalar Rust ni cargo.

| | `cargo build` | `cargo build --release` |
|---|---|---|
| Tarda en compilar | Poco | Más |
| Velocidad del programa | Lenta | Rápida |
| Para | Desarrollar | Publicar |

La diferencia de velocidad no es pequeña. En modo de desarrollo el compilador casi no optimiza, para que compilar sea rápido
y depurar sea fácil. El mismo programa puede correr varias veces más rápido con `--release`.
Por eso, nunca midas el rendimiento de tu API sin `--release`: estarías midiendo la versión lenta.

Dos cuidados:

- El binario es para **un sistema y un procesador**. Compilado en Windows no corre en Linux. Lo más simple es compilar dentro de Docker.
- Sube `Cargo.lock` a git. Guarda la versión exacta de cada dependencia: así el servidor compila lo mismo que tú.

### Configuración por entorno

En tu máquina el servidor escucha en `127.0.0.1` (solo tú). Dentro de un contenedor tiene que escuchar en `0.0.0.0`.
Eso se lee del entorno, no se escribe fijo:

```rust
let direccion = std::env::var("DIRECCION").unwrap_or_else(|_| String::from("127.0.0.1:3000"));
let escucha = TcpListener::bind(&direccion).await?;
```

`unwrap_or_else` no es un `unwrap`: da un valor por defecto, no un panic. Las contraseñas y claves también van por entorno, nunca en el código.

Es la idea de las aplicaciones de «doce factores»: el mismo binario sirve en tu máquina, en pruebas y en producción,
y lo único que cambia son las variables de entorno. Así no hay que recompilar para cambiar un puerto,
ni guardar una contraseña en git.

### Imagen Docker pequeña

La idea es construir en **dos etapas**: una imagen grande con el compilador, y otra pequeña que solo recibe el binario.

`Dockerfile`:

```dockerfile
# Etapa 1: compilar
FROM rust:1-bookworm AS constructor
WORKDIR /app
COPY . .
RUN cargo build --release --locked

# Etapa 2: solo el binario
FROM debian:bookworm-slim
COPY --from=constructor /app/target/release/api-tareas /usr/local/bin/api-tareas
ENV DIRECCION=0.0.0.0:3000
EXPOSE 3000
USER nobody
CMD ["api-tareas"]
```

`.dockerignore`:

```
target/
.git/
```

```
docker build -t api-tareas .
docker run --rm -p 3000:3000 api-tareas
docker images api-tareas
```

**Compruébalo en la documentación**: las etiquetas `rust:1-bookworm` y `debian:bookworm-slim` existían al escribir el curso,
pero las etiquetas de Docker Hub cambian. Mira las vigentes en la página de cada imagen. Las dos etapas deben usar
**la misma versión de Debian**: si no, el binario puede no arrancar por una biblioteca del sistema distinta.

La imagen final no tiene compilador ni código fuente. Solo el sistema mínimo y tu programa.
Mira su tamaño con `docker images` y compáralo con una imagen de PHP, Python o Node con sus dependencias.

La línea `USER nobody` hace que el programa no corra como administrador dentro del contenedor:
si alguien encontrara un fallo en tu API, tendría muchos menos permisos para hacer daño.
Y `.dockerignore` evita copiar `target/` a la etapa de compilación: pesa mucho y, de todos modos, se compila de cero adentro.

Se puede ir más lejos: compilar de forma estática y usar una imagen vacía. Es un buen tema para después;
búscalo en la documentación como «musl» y «FROM scratch».

Para un servidor de verdad falta además el **apagado ordenado**: terminar los pedidos en curso antes de salir.
Axum lo ofrece junto a `axum::serve`. Compruébalo en la documentación de tu versión.

### El error típico

Al compilar en Docker:

```
error: the lock file Cargo.lock needs to be updated but --locked was passed to prevent this
```

Cambiaste `Cargo.toml` y no se actualizó `Cargo.lock`. Ejecuta `cargo check` en tu máquina y sube el `Cargo.lock` nuevo.

`--locked` está en el `Dockerfile` a propósito: hace que la compilación falle antes que usar versiones distintas de las que probaste.
Es mejor un error claro al construir que una sorpresa en producción. Lo mismo vale para cualquier servidor que compile tu código.

Al arrancar el contenedor, si el navegador no conecta: casi siempre el servidor escucha en `127.0.0.1` dentro del contenedor.
Tiene que ser `0.0.0.0`.

<!-- capitulo -->

## Pídeselo al agente

> En mi copia de ejercicios/07-api, cambia el almacén en memoria por SQLite con sqlx 0.9.
> Antes de escribir código, lee la documentación de sqlx 0.9 en docs.rs y dime qué features necesito y cómo se conecta a SQLite.
> Después hazlo en pasos pequeños: primero la conexión y la tabla, luego una ruta cada vez. Las pruebas existentes deben seguir pasando,
> usando una base en memoria. Sin unwrap fuera de las pruebas.

Fíjate en dos cosas del pedido: le mandas **leer la documentación de la versión** antes de escribir, y le pides **pasos pequeños**.

¿Por qué pasos pequeños? Porque un cambio grande, de veinte archivos de una vez, es casi imposible de revisar.
Si algo falla, no sabes cuál de los cambios lo rompió. Con pasos pequeños, después de cada uno ejecutas las pruebas:
si pasan, haces un commit y sigues; si fallan, el culpable está en las pocas líneas que acabas de cambiar.
Es la misma idea que compilar seguido, desde la lección 1.

Fíjate también en la base en memoria para las pruebas. SQLite permite una base que vive solo mientras corre el programa:
cada prueba empieza con una base vacía y no deja archivos sueltos. Cómo se escribe la conexión para eso,
compruébalo en la documentación de sqlx.

Si el agente propone un ORM u otra biblioteca en lugar de sqlx, pregunta por qué. A veces hay buenos motivos,
pero en este curso conviene ver el SQL.

## Revisa lo que hizo

- `cargo check`, `cargo clippy`, `cargo test`. Las siete pruebas de antes siguen pasando, sin haberlas cambiado.
- **SQL**: ¿todos los datos entran con `.bind()`? Busca `format!` cerca de un `SELECT`, `INSERT`, `UPDATE` o `DELETE`.
- **Versión**: ¿la de `Cargo.toml` es la que le pediste? ¿Leyó la documentación o escribió de memoria? Pregúntaselo.
- **Estado**: ¿quedó algún `Mutex` que ya no hace falta?
- **Errores**: ¿un fallo de la base da 500 con mensaje general, y el detalle va al registro?
- **Secretos**: ¿hay alguna contraseña o clave en el código o en el `Dockerfile`? No debe.
- **Docker**: construye la imagen y pruébala tú con `curl`. ¿El contenedor corre con un usuario sin privilegios?

Esta lista resume todo el curso. Las pruebas, el `unwrap`, los `clone`, los secretos y la versión de cada biblioteca
ya aparecieron en lecciones anteriores. Revisar el trabajo del agente no es desconfiar de él:
es lo mismo que harías con el código de una persona que recién llega al equipo. Lee, pregunta lo que no entiendes y prueba tú.

## Práctica

1. Copia `ejercicios/07-api` a tu carpeta de práctica y pásalo a SQLite, con el agente y en pasos pequeños.
2. Apaga el servidor, vuelve a encenderlo y comprueba que las tareas siguen ahí.
3. Compila con `--release` y compara el tamaño y la velocidad de arranque con la versión normal.
4. Arma la imagen Docker, ejecútala y mira cuánto pesa.

En el paso 2, no te conformes con que las pruebas pasen. Crea dos o tres tareas con `curl`, detén el servidor con Ctrl+C,
arráncalo de nuevo y pide la lista. Si las tareas siguen ahí, la base guarda en el archivo.
Si desaparecen, probablemente quedó conectada a una base en memoria también fuera de las pruebas.

En el paso 3, mide el arranque con un reloj o con la orden `time` de tu terminal, si la tiene. Las dos versiones arrancan rápido,
pero el binario de `--release` suele pesar menos y responder mucho más rápido cuando hay muchos pedidos.
Anota los números: te servirán para comparar con lo que conoces de PHP, Python o Node.

## Listo cuando…

- Tus datos sobreviven a un reinicio.
- No hay ningún SQL armado con `format!`.
- La imagen arranca y responde en `/salud`.
- Sabes decir qué partes de esta lección comprobaste tú en la documentación.

Siguiente: el proyecto final, en [la ruta](ruta.md). Y marca tu avance en [progreso](progreso.md).
