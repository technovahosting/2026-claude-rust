//! Lección 5: `Option`, `Result` y el operador `?`.
//!
//! Cambia cada `todo!()` por tu código y ejecuta `cargo test`.
//! Regla del ejercicio: ningún `unwrap()` ni `expect()` fuera de las pruebas.

use std::fmt;

/// Ya está hecha: busca el precio (en centavos) de un producto. Puede no existir: `Option`.
pub fn buscar_precio(codigo: &str) -> Option<u32> {
    match codigo {
        "cafe" => Some(1500),
        "pan" => Some(500),
        "jugo" => Some(1200),
        _ => None,
    }
}

/// Reto 1. El precio del producto, o 0 si no existe.
/// Pista: `Option` tiene `unwrap_or(valor)`, que no puede fallar.
pub fn precio_o_cero(codigo: &str) -> u32 {
    todo!()
}

/// Reto 2. El precio con un descuento del 10 %, si el producto existe.
/// Pista: `.map(|precio| ...)` transforma lo que hay dentro del `Some` y deja el `None` igual.
pub fn precio_con_descuento(codigo: &str) -> Option<u32> {
    todo!()
}

/// Todo lo que puede salir mal al leer una línea de pedido.
#[derive(Debug, PartialEq)]
pub enum ErrorPedido {
    /// El código no está en la lista. Lleva el código que llegó.
    CodigoDesconocido(String),
    /// La cantidad no es un número mayor que cero. Lleva el texto que llegó.
    CantidadInvalida(String),
    /// La línea no trae cantidad.
    SinCantidad,
    /// La línea está vacía.
    LineaVacia,
}

/// Ya está hecho: el mensaje para personas de cada error.
impl fmt::Display for ErrorPedido {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorPedido::CodigoDesconocido(codigo) => write!(f, "no existe el producto «{codigo}»"),
            ErrorPedido::CantidadInvalida(texto) => write!(f, "«{texto}» no es una cantidad válida"),
            ErrorPedido::SinCantidad => write!(f, "falta la cantidad"),
            ErrorPedido::LineaVacia => write!(f, "la línea está vacía"),
        }
    }
}

impl std::error::Error for ErrorPedido {}

/// Reto 3. Convierte "3" en `Ok(3)`. Si no es un número, o es 0, devuelve
/// `Err(ErrorPedido::CantidadInvalida(...))` con el texto recibido.
/// Pista: `texto.parse::<u32>()` da un `Result`. Cambia su error con
/// `.map_err(|_| ErrorPedido::CantidadInvalida(texto.to_string()))` y sácale el valor con `?`.
pub fn leer_cantidad(texto: &str) -> Result<u32, ErrorPedido> {
    todo!()
}

/// Reto 4. Recibe una línea como "cafe 3" y devuelve el total en centavos: precio × cantidad.
/// Errores, en este orden: línea vacía, código desconocido, sin cantidad, cantidad inválida.
/// Pistas: `let mut partes = linea.split_whitespace();` y luego `partes.next()` da un `Option`.
/// `opcion.ok_or(ErrorPedido::...)` convierte un `Option` en `Result`, y `?` devuelve el error.
pub fn total_linea(linea: &str) -> Result<u32, ErrorPedido> {
    todo!()
}

/// Reto 5. Suma el total de varias líneas. Si una falla, devuelve ese error y no sigue.
/// Pista: un `for` con `total_linea(linea)?` dentro.
pub fn total_pedido(lineas: &[&str]) -> Result<u32, ErrorPedido> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reto_1_precio_o_cero() {
        assert_eq!(precio_o_cero("pan"), 500);
        assert_eq!(precio_o_cero("caviar"), 0);
    }

    #[test]
    fn reto_2_descuento() {
        assert_eq!(precio_con_descuento("cafe"), Some(1350));
        assert_eq!(precio_con_descuento("caviar"), None);
    }

    #[test]
    fn reto_3_leer_cantidad() {
        assert_eq!(leer_cantidad("3"), Ok(3));
        assert_eq!(leer_cantidad("tres"), Err(ErrorPedido::CantidadInvalida(String::from("tres"))));
        assert_eq!(leer_cantidad("-1"), Err(ErrorPedido::CantidadInvalida(String::from("-1"))));
        assert_eq!(leer_cantidad("0"), Err(ErrorPedido::CantidadInvalida(String::from("0"))));
    }

    #[test]
    fn reto_4_total_linea() {
        assert_eq!(total_linea("cafe 3"), Ok(4500));
        assert_eq!(total_linea("  pan   2 "), Ok(1000));
        assert_eq!(total_linea(""), Err(ErrorPedido::LineaVacia));
        assert_eq!(total_linea("te 1"), Err(ErrorPedido::CodigoDesconocido(String::from("te"))));
        assert_eq!(total_linea("pan"), Err(ErrorPedido::SinCantidad));
        assert_eq!(total_linea("pan x"), Err(ErrorPedido::CantidadInvalida(String::from("x"))));
    }

    #[test]
    fn reto_5_total_pedido() {
        assert_eq!(total_pedido(&["cafe 1", "pan 2"]), Ok(2500));
        assert_eq!(total_pedido(&[]), Ok(0));
        assert_eq!(total_pedido(&["cafe 1", "pan", "te 1"]), Err(ErrorPedido::SinCantidad));
    }

    #[test]
    fn los_errores_tienen_mensaje() {
        assert_eq!(ErrorPedido::SinCantidad.to_string(), "falta la cantidad");
    }
}
