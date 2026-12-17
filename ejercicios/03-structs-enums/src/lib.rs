//! Lección 4: structs, enums y `match`.
//!
//! Cambia cada `todo!()` por tu código y ejecuta `cargo test`.

/// Un producto de una tienda. El precio va en centavos para no usar decimales con dinero.
#[derive(Debug, Clone, PartialEq)]
pub struct Producto {
    pub nombre: String,
    pub precio_centavos: u32,
    pub existencias: u32,
}

impl Producto {
    /// Reto 1. Crea un producto con 0 existencias.
    /// Pista: `nombre.to_string()` convierte el `&str` prestado en un `String` propio.
    pub fn nuevo(nombre: &str, precio_centavos: u32) -> Producto {
        todo!()
    }

    /// Reto 2. `true` si queda al menos uno. `&self`: solo mira.
    pub fn hay(&self) -> bool {
        todo!()
    }

    /// Reto 3. Suma `cantidad` a las existencias. `&mut self`: cambia el producto.
    pub fn reponer(&mut self, cantidad: u32) {
        todo!()
    }

    /// Reto 4. Vende una unidad: resta 1 y devuelve `true`. Si no queda ninguna, no cambia nada
    /// y devuelve `false`.
    pub fn vender(&mut self) -> bool {
        todo!()
    }
}

/// El estado de un pedido. Una variante puede llevar datos: `Enviado` lleva el número de guía.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pedido {
    Pendiente,
    Enviado { guia: u32 },
    Entregado,
    Cancelado,
}

/// Reto 5. Devuelve el texto de cada estado:
/// "pendiente", "enviado con guía 77" (con su número), "entregado", "cancelado".
/// Pista: `match pedido { Pedido::Enviado { guia } => format!(...), ... }`.
pub fn descripcion(pedido: &Pedido) -> String {
    todo!()
}

/// Reto 6. Solo se puede cancelar un pedido pendiente.
/// Pista: prueba `matches!(pedido, Pedido::Pendiente)` o un `match` con `_` para el resto.
pub fn se_puede_cancelar(pedido: &Pedido) -> bool {
    todo!()
}

/// Reto 7. Avanza un paso: Pendiente pasa a Enviado con la guía dada; Enviado pasa a Entregado.
/// Entregado y Cancelado se quedan como están.
pub fn avanzar(pedido: Pedido, guia: u32) -> Pedido {
    todo!()
}

/// Las variantes también pueden llevar datos sin nombre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Figura {
    Circulo(f64),
    Rectangulo(f64, f64),
}

/// Reto 8. Área: círculo = π × radio²; rectángulo = ancho × alto.
/// Pista: π es `std::f64::consts::PI`.
pub fn area(figura: &Figura) -> f64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reto_1_nuevo() {
        let p = Producto::nuevo("café", 1500);
        assert_eq!(p.nombre, "café");
        assert_eq!(p.precio_centavos, 1500);
        assert_eq!(p.existencias, 0);
    }

    #[test]
    fn reto_2_y_3_hay_y_reponer() {
        let mut p = Producto { nombre: String::from("pan"), precio_centavos: 500, existencias: 0 };
        assert!(!p.hay());
        p.reponer(3);
        p.reponer(2);
        assert_eq!(p.existencias, 5);
        assert!(p.hay());
    }

    #[test]
    fn reto_4_vender() {
        let mut p = Producto { nombre: String::from("pan"), precio_centavos: 500, existencias: 1 };
        assert!(p.vender());
        assert_eq!(p.existencias, 0);
        assert!(!p.vender());
        assert_eq!(p.existencias, 0);
    }

    #[test]
    fn reto_5_descripcion() {
        assert_eq!(descripcion(&Pedido::Pendiente), "pendiente");
        assert_eq!(descripcion(&Pedido::Enviado { guia: 77 }), "enviado con guía 77");
        assert_eq!(descripcion(&Pedido::Entregado), "entregado");
        assert_eq!(descripcion(&Pedido::Cancelado), "cancelado");
    }

    #[test]
    fn reto_6_cancelar() {
        assert!(se_puede_cancelar(&Pedido::Pendiente));
        assert!(!se_puede_cancelar(&Pedido::Enviado { guia: 1 }));
        assert!(!se_puede_cancelar(&Pedido::Entregado));
        assert!(!se_puede_cancelar(&Pedido::Cancelado));
    }

    #[test]
    fn reto_7_avanzar() {
        assert_eq!(avanzar(Pedido::Pendiente, 9), Pedido::Enviado { guia: 9 });
        assert_eq!(avanzar(Pedido::Enviado { guia: 9 }, 0), Pedido::Entregado);
        assert_eq!(avanzar(Pedido::Entregado, 0), Pedido::Entregado);
        assert_eq!(avanzar(Pedido::Cancelado, 0), Pedido::Cancelado);
    }

    #[test]
    fn reto_8_area() {
        assert!((area(&Figura::Rectangulo(2.0, 3.5)) - 7.0).abs() < 1e-9);
        assert!((area(&Figura::Circulo(1.0)) - std::f64::consts::PI).abs() < 1e-9);
    }
}
