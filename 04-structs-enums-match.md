# 4. Structs, enums y match

**Tiempo:** 3,5 horas (1 de lectura, 2,5 de práctica). **Ejercicio:** [ejercicios/03-structs-enums](ejercicios/03-structs-enums).

## Qué es

Rust no tiene clases ni herencia. Tiene dos piezas para modelar datos:

| Pieza | Qué es | Parecido a |
|---|---|---|
| `struct` | Varios datos juntos, con nombre: esto **y** esto | Una clase solo con propiedades |
| `enum` | Una de varias opciones: esto **o** esto | Un tipo con casos; cada caso puede llevar datos |

Los métodos se escriben aparte, en un bloque `impl`. Y `match` obliga a tratar **todos** los casos de un enum.

## Ejemplo mínimo

```rust
#[derive(Debug, Clone, PartialEq)]
struct Producto {
    nombre: String,
    precio_centavos: u32,
}

impl Producto {
    // Función asociada: se llama Producto::nuevo(...). No hay constructores especiales.
    fn nuevo(nombre: &str, precio_centavos: u32) -> Producto {
        Producto { nombre: nombre.to_string(), precio_centavos }
    }

    // &self: solo mira
    fn es_caro(&self) -> bool {
        self.precio_centavos > 10_000
    }

    // &mut self: cambia
    fn rebajar(&mut self, centavos: u32) {
        self.precio_centavos -= centavos;
    }
}
```

`self` sigue las reglas de la lección 3: `&self` presta para leer, `&mut self` presta para cambiar,
y `self` a secas se queda con el valor.

La línea `#[derive(...)]` le pide al compilador que escriba código por ti:

| Derive | Qué da |
|---|---|
| `Debug` | Poder imprimirlo con `{:?}` |
| `Clone` | El método `.clone()` |
| `PartialEq` | Poder comparar con `==` |
| `Copy` | Que se copie solo, como un número (solo para tipos pequeños) |

Un enum:

```rust
enum Pedido {
    Pendiente,
    Enviado { guia: u32 },      // esta variante lleva un dato
    Cancelado(String),          // esta lleva el motivo
}

fn describir(pedido: &Pedido) -> String {
    match pedido {
        Pedido::Pendiente => String::from("pendiente"),
        Pedido::Enviado { guia } => format!("enviado con guía {guia}"),
        Pedido::Cancelado(motivo) => format!("cancelado: {motivo}"),
    }
}
```

`match` compara con cada patrón y **saca los datos** de dentro de la variante. `_` significa «cualquier otro caso».

La ventaja frente a un texto como `"pendiente"` o un número de estado: no existe un estado mal escrito,
y un pedido pendiente **no puede** tener guía. Los estados imposibles no se pueden construir.

Un detalle del ejemplo: el precio se guarda en **centavos**, como entero, y no como `f64`. Los decimales de la computadora
no representan exactamente cantidades como 0,1, y en dinero esos restos se acumulan. Con enteros, cada suma es exacta.

Y otro: `rebajar` resta sin mirar. Si la rebaja es mayor que el precio, un `u32` no puede quedar negativo,
y en modo de desarrollo el programa se detiene. Una versión más cuidadosa usaría `checked_sub`, que devuelve un `Option`.
Lo verás en la lección 5.

## El error típico del compilador

Añade una variante y olvida un caso:

```rust
fn describir(pedido: &Pedido) -> String {
    match pedido {
        Pedido::Pendiente => String::from("pendiente"),
        Pedido::Enviado { guia } => format!("enviado con guía {guia}"),
    }
}
```

```
error[E0004]: non-exhaustive patterns: `&Pedido::Cancelado(_)` not covered
 --> src/main.rs:8:11
  |
8 |     match pedido {
  |           ^^^^^^ pattern `&Pedido::Cancelado(_)` not covered
  |
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
```

Léelo: dice exactamente qué caso falta. Este error es un regalo: cuando añadas un estado nuevo dentro de seis meses,
el compilador te llevará a cada `match` que hay que tocar.

Por eso, cuidado con `_ =>`: tapa también los casos que todavía no existen. Úsalo solo cuando de verdad
«todo lo demás» se trata igual.

Otros dos que verás:

- `E0063: missing field`: al crear un struct faltó un campo.
- `E0596: cannot borrow as mutable`: llamaste a un método `&mut self` sobre una variable sin `mut`.

## Pídeselo al agente

> Modela con un enum los estados de un turno médico: pedido, confirmado (con fecha), atendido y cancelado (con motivo).
> Escribe una función que diga si se puede cancelar. Usa match sin el caso `_`. Añade pruebas.

## Revisa lo que hizo

- `cargo check`, `cargo clippy`, `cargo test`.
- ¿Usó `_ =>` aunque le pediste que no? Quítalo y mira si el compilador pide algún caso.
- ¿Hay campos `bool` u `Option` que deberían ser variantes? Por ejemplo `cancelado: bool` junto a `motivo: Option<String>`
  permite un turno cancelado sin motivo. Un enum no lo permite.
- ¿Los métodos que solo leen usan `&self` y no `&mut self` ni `self`?
- ¿Puso `#[derive(Clone)]` y luego clonó sin necesidad?

## Práctica

```
cargo test --manifest-path ejercicios/03-structs-enums/Cargo.toml
```

Ocho retos. Después añade tú una variante `Devuelto` al enum `Pedido` y deja que el compilador te diga qué falta.

## Listo cuando…

- Las pruebas pasan.
- Explicas cuándo usar struct y cuándo enum con un ejemplo tuyo.
- Sabes qué significan `&self`, `&mut self` y `self`.

Siguiente: [5. Option, Result y ?](05-option-result.md)
