# 3. Propiedad y préstamos

**Tiempo:** 7,5 horas (2 de lectura, 5,5 de práctica). Una semana entera. **Ejercicio:** [ejercicios/02-propiedad](ejercicios/02-propiedad).

Aquí se atasca casi todo el mundo. Es normal. Ve despacio, escribe cada ejemplo a mano y compílalo.
Si esta lección queda clara, el resto del curso es mucho más fácil.

## Qué es

Un programa guarda datos en memoria y en algún momento hay que liberarla.
En PHP, Python y JavaScript eso lo hace un recolector de basura mientras el programa corre.
Rust no tiene recolector. Usa tres reglas que se comprueban **al compilar**:

1. Cada valor tiene **un solo dueño**: una variable.
2. Cuando el dueño deja de existir (se cierra su llave `}`), el valor se libera.
3. Los demás pueden tomar el valor **prestado**, con un límite: **muchos lectores o un solo escritor**, nunca las dos cosas a la vez.

Piensa en un libro. Tiene un dueño. El dueño puede **regalarlo** (mover): ya no lo tiene.
Puede **prestarlo para leer** a varias personas a la vez. O puede **prestarlo para escribir en él** a una sola persona,
y mientras tanto nadie más lo lee. Y un préstamo no puede durar más que el libro.

¿Por qué tanto trabajo? Porque los dos caminos de siempre tienen un costo. Liberar la memoria a mano, como en C,
provoca fallos graves cuando alguien se olvida o libera dos veces. Un recolector de basura evita esos fallos,
pero gasta tiempo y memoria mientras el programa corre. Rust toma lo mejor de los dos: la memoria se libera sola,
en el momento exacto, y el costo se paga una sola vez, al compilar.

## Parte 1: mover

```rust
let a = String::from("hola");
let b = a;              // el texto pasa a ser de b
println!("{a}");        // error: a ya no tiene nada
```

```
error[E0382]: borrow of moved value: `a`
 --> src/main.rs:4:15
  |
2 |     let a = String::from("hola");
  |         - move occurs because `a` has type `String`, which does not implement the `Copy` trait
3 |     let b = a;
  |             - value moved here
4 |     println!("{a}");
  |               ^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let b = a.clone();
  |              ++++++++
```

Cómo leerlo, de arriba abajo:

- `value moved here`: en la línea 3 el valor **cambió de dueño**.
- `value borrowed here after move`: en la línea 4 intentas usar al dueño anterior.
- `does not implement the Copy trait`: el tipo no se copia solo. Por eso se movió.
- `help: consider cloning`: la ayuda propone copiar. **Casi nunca es lo que quieres.** Lo que quieres casi siempre es prestar (parte 3).

En otros lenguajes, `b = a` deja dos nombres para el mismo dato. En Rust, no: deja uno.

¿Por qué mover y no copiar? Un `String` guarda sus letras en otra parte de la memoria; la variable solo tiene
la dirección, el largo y la capacidad. Si `b = a` copiara solo esa dirección, habría dos dueños del mismo texto,
y al cerrarse la llave los dos intentarían liberarlo. Liberar dos veces es justo el fallo que Rust quiere impedir.
Copiar todas las letras, en cambio, sería lento sin que nadie lo pidiera. Por eso Rust elige lo tercero:
el valor cambia de dueño y el anterior queda vacío.

**Pasar un valor a una función también lo mueve:**

```rust
fn imprimir(texto: String) {
    println!("{texto}");
}                                  // aquí se libera texto

let saludo = String::from("hola");
imprimir(saludo);
imprimir(saludo);                  // error E0382: use of moved value
```

La función se quedó con el texto y lo liberó al terminar. Para usar `saludo` otra vez, la función tendría que
devolverlo o, mejor, pedirlo prestado. Eso viene en la parte 3.

## Parte 2: copiar

Con números no pasa:

```rust
let a = 5;
let b = a;
println!("{a} {b}");    // bien
```

Los tipos pequeños y simples se **copian** en lugar de moverse: enteros, decimales, `bool`, `char`,
y las tuplas hechas solo de esos tipos. Se dice que son `Copy`.

`String`, `Vec` y casi todo lo que guarda datos de tamaño variable **no** son `Copy`: se mueven.

`.clone()` hace una copia completa a propósito. Es correcto cuando de verdad necesitas dos datos independientes.
Es un parche cuando lo pones solo para que el compilador se calle.

Un `clone()` con motivo: guardas una lista original y quieres ordenar una versión aparte, sin tocar la primera.
Ahí necesitas dos listas de verdad. Un `clone()` parche: el compilador dice `value moved here` y añades `.clone()`
sin preguntarte por qué se movió. El programa compila, pero copia datos sin motivo y esconde lo que había que aprender.

<!-- capitulo -->

## Parte 3: prestar para leer (`&`)

```rust
fn largo(texto: &String) -> usize {
    texto.len()
}

let saludo = String::from("hola");
let n = largo(&saludo);            // se presta
println!("{saludo} tiene {n}");    // saludo sigue siendo nuestro
```

`&saludo` crea una **referencia**: un préstamo de solo lectura. La función mira el dato y lo devuelve al terminar.
Puedes tener todas las referencias de lectura que quieras a la vez.

Ahora se entiende lo de los dos textos:

| Tipo | Qué es | Cuándo |
|---|---|---|
| `String` | Texto **propio**. Tiene dueño. Puede crecer | Para guardar o construir un texto |
| `&str` | Texto **prestado**: una vista de un texto que es de otro | Para recibir un texto que solo vas a leer |

Regla práctica: los parámetros que solo leen texto se escriben `&str`. Así aceptan `"literal"` y también `&mi_string`.
Lo mismo con las listas: `&[i32]` en lugar de `&Vec<i32>`.

Si la función pide `&str` y tú tienes un `String`, basta con escribir `&saludo`: Rust convierte solo el `&String` en `&str`.
Al revés no funciona, porque un `&str` no es dueño de nada y no puede volverse un `String` sin copiar el texto.

## Parte 4: prestar para cambiar (`&mut`)

```rust
fn gritar(texto: &mut String) {
    texto.push('!');
}

let mut saludo = String::from("hola");
gritar(&mut saludo);
println!("{saludo}");    // hola!
```

Tres cosas tienen que decir `mut`: la variable (`let mut`), el préstamo (`&mut saludo`) y el parámetro (`&mut String`).

Parece mucho, pero tiene un motivo: quien lee la llamada `gritar(&mut saludo)` sabe, sin abrir la función,
que `saludo` puede cambiar. En otros lenguajes eso no se ve en la llamada.

Y aquí está la regla 3: **o muchos lectores, o un escritor.**

```rust
let mut lista = vec![1, 2, 3];
let primero = &lista[0];     // préstamo de lectura
lista.push(4);               // préstamo de escritura: error
println!("{primero}");       // el de lectura todavía se usa aquí
```

```
error[E0502]: cannot borrow `lista` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let primero = &lista[0];
  |                    ----- immutable borrow occurs here
4 |     lista.push(4);
  |     ^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{primero}");
  |               --------- immutable borrow later used here
```

Este mensaje tiene **tres marcas** y hay que leer las tres:

1. Dónde empezó el préstamo de lectura (línea 3).
2. Dónde quisiste escribir (línea 4).
3. Dónde se **sigue usando** el de lectura (línea 5). Esta es la clave.

¿Por qué lo prohíbe? `push` puede mudar la lista a otro lugar de la memoria. `primero` quedaría apuntando a un lugar
que ya no es válido. En C eso es un fallo de seguridad. En Rust no compila.

Arreglos posibles, del mejor al peor:

- **Acortar el préstamo**: usa `primero` antes del `push`. Un préstamo termina en su último uso, no en la llave.
- **Copiar el valor pequeño**: `let primero = lista[0];` (un `i32` se copia; ya no hay préstamo).
- **Clonar**: solo si de verdad necesitas dos datos.

El hermano de este error es `E0499`: dos préstamos `&mut` a la vez. Se lee igual.

Mira este caso, que sí compila:

```rust
let mut lista = vec![1, 2, 3];
let primero = &lista[0];
println!("{primero}");       // último uso del préstamo
lista.push(4);               // ya no hay préstamo vivo: bien
```

Es casi el mismo código de antes; solo cambió el orden. El compilador mira dónde se usa cada préstamo
por última vez, no dónde se cierra la llave.

## Parte 5: un préstamo no dura más que el dueño

```rust
fn crear() -> &String {
    let texto = String::from("hola");
    &texto
}                    // texto se libera aquí: la referencia quedaría colgando
```

```
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:15
  |
1 | fn crear() -> &String {
  |               ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
```

Lee la última línea: «devuelves algo prestado, pero no hay de quién prestarlo».
El arreglo es devolver el valor entero: `fn crear() -> String`. El dueño pasa a ser quien llama.
El compilador puede proponer también `&'static String`. No lo aceptes: casi nunca es lo que quieres.

A veces el compilador no puede saber de dónde sale el préstamo:

```rust
fn mas_largo(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}
```

```
error[E0106]: missing lifetime specifier
  |
1 | fn mas_largo(a: &str, b: &str) -> &str {
  |                 ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
  |             ++++     ++          ++          ++
```

`'a` es una **vida** (en inglés, *lifetime*): un nombre para «cuánto dura un préstamo».
La firma corregida dice: «el resultado vale mientras valgan `a` y `b`». No cambia nada al ejecutar. Es solo información para el compilador.

Una idea equivocada muy común es creer que `'a` hace que un dato viva más. No lo hace.
Una vida solo **describe** una relación que ya existe. Si el dato muere antes, el compilador se queja igual, con `'a` o sin ella.

En este curso casi no escribirás vidas. Con una función y un solo parámetro prestado, el compilador las deduce.
Si te ves poniendo `'a` en muchos sitios, para: casi siempre hay un diseño más simple, con datos propios.

<!-- capitulo -->

## Resumen de firmas

Lee una función por lo que pide:

| Parámetro | Significa | Quien llama, después… |
|---|---|---|
| `texto: String` | «Me lo quedo» | ya no puede usarlo |
| `texto: &str` o `&String` | «Lo miro y te lo devuelvo» | lo sigue teniendo, igual |
| `texto: &mut String` | «Lo cambio y te lo devuelvo» | lo sigue teniendo, cambiado |

Para elegir la firma de una función tuya, pregúntate qué hace con el dato. Si solo lo lee, pide `&str` o `&[T]`.
Si lo cambia y quien llama lo necesita después, pide `&mut`. Si lo guarda dentro de otra cosa, por ejemplo en un struct
que vivirá más que la llamada, pide el valor entero. Empieza siempre por lo más modesto, el préstamo de lectura,
y sube solo si el diseño lo pide.

Lo mismo vale para lo que devuelve. Si la función fabrica un dato nuevo, lo devuelve entero: `String`, `Vec`.
Devolver una referencia solo tiene sentido si apunta a algo que recibió como parámetro.

## Seis programas rotos

Para cada uno: **predice el error**, compílalo en un proyecto de prueba, lee el mensaje entero y arréglalo **sin `clone()`**.

```rust
// 1
let nombres = vec![String::from("Ana"), String::from("Luz")];
let otros = nombres;
println!("{}", nombres.len());
```

```rust
// 2
fn contar(lista: Vec<i32>) -> usize { lista.len() }
let numeros = vec![1, 2, 3];
let n = contar(numeros);
println!("{n} de {numeros:?}");
```

```rust
// 3
let texto = String::from("hola");
texto.push('!');
```

```rust
// 4
let mut texto = String::from("hola");
let a = &mut texto;
let b = &mut texto;
a.push('!');
b.push('?');
```

```rust
// 5
let mut lista = vec![1, 2, 3];
for n in &lista {
    if *n == 2 { lista.push(4); }
}
```

```rust
// 6
let referencia;
{
    let texto = String::from("hola");
    referencia = &texto;
}
println!("{referencia}");
```

Pistas: 1 y 2 son de mover. 3 es de `mut`. 4 y 5 son de «muchos lectores o un escritor». 6 es de «el préstamo dura más que el dueño» (`E0597`).
En el programa 2, `{numeros:?}` imprime la lista en formato de depuración.

No te saltes la predicción. Escribir en un papel «error de mover en la línea 3» antes de compilar te obliga
a aplicar las reglas con tu cabeza, no con la del compilador. Si fallas, no pasa nada: compara tu predicción
con el mensaje y busca qué regla no viste. Ese ejercicio es el que hace que, en unas semanas, tu código compile a la primera.

## Pídeselo al agente

> Tengo este error de Rust [pega el mensaje completo]. No me des el código arreglado.
> Explícame qué regla de propiedad rompe, en qué línea, y dame dos formas de arreglarlo sin clone().

## Revisa lo que hizo

Los agentes, cuando el compilador protesta, tienden a salir por el camino corto. Busca estas señales:

- **`.clone()` nuevo donde había un error de préstamo.** Pregunta: ¿se necesitan dos copias, o bastaba con `&`?
- **Parámetros `String` o `Vec<T>` en funciones que solo leen.** Deberían ser `&str` o `&[T]`.
- **`'static` o vidas `'a` por todas partes.** Suele ser señal de un diseño forzado.
- **`Rc<RefCell<…>>` o `Arc<Mutex<…>>` en código de una sola tarea.** Sirven para compartir de verdad (lección 8), no para esquivar reglas.
- **`unsafe`.** En este curso, nunca.
- Y lo de siempre: `cargo check`, `cargo clippy` y `cargo test`, ejecutados por ti.

Buscar los `clone()` es rápido: `git diff` y mira las líneas nuevas.

No todos los `clone()` son malos. Si el agente da un motivo concreto, como guardar una copia antes de cambiar el original,
acéptalo. Lo que no vale es «lo puse porque el compilador se quejaba»: ahí hay algo que entender, y es justo lo que esta lección enseña.

## Práctica

```
cargo test --manifest-path ejercicios/02-propiedad/Cargo.toml
```

Ocho retos. La pista de cada uno está en su firma. Ninguno necesita `clone()`.

Lee también el capítulo 4 del libro oficial (está en [recursos](recursos.md)). Dice lo mismo con otras palabras, y eso ayuda.

## Listo cuando…

- Las ocho pruebas pasan, sin `clone()`.
- Arreglaste los seis programas rotos y acertaste el tipo de error en al menos cuatro.
- Dices de memoria las tres reglas.
- Ves `E0382` o `E0502` y sabes qué buscar: «dónde se movió» o «qué préstamo sigue vivo».

Siguiente: [4. Structs, enums y match](04-structs-enums-match.md)
