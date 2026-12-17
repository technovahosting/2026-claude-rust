//! Lección 2: variables, tipos, funciones, `if` y bucles.
//!
//! Cambia cada `todo!()` por tu código y ejecuta `cargo test`.
//! Mientras quede un `todo!()`, su prueba falla: es lo esperado.
//! Los avisos «unused variable» desaparecen cuando uses el parámetro.

/// Reto 1. Devuelve el doble de `n`.
pub fn doble(n: i32) -> i32 {
    todo!()
}

/// Reto 2. Convierte grados Celsius a Fahrenheit: f = c × 9 / 5 + 32.
/// Pista: con `f64` los números se escriben con punto: `9.0`, no `9`.
pub fn celsius_a_fahrenheit(c: f64) -> f64 {
    todo!()
}

/// Reto 3. `true` si la edad es 18 o más.
pub fn es_mayor_de_edad(edad: u8) -> bool {
    todo!()
}

/// Reto 4. Devuelve "Hola, Ana" si `nombre` es "Ana".
/// Pista: `format!("Hola, {nombre}")` crea un `String` nuevo.
pub fn saludo(nombre: &str) -> String {
    todo!()
}

/// Reto 5. Devuelve "negativo", "cero" o "positivo".
/// Pista: `if` es una expresión: su resultado puede ser el valor de la función.
pub fn clasificar(n: i32) -> &'static str {
    todo!()
}

/// Reto 6. Suma 1 + 2 + ... + n con un bucle `for`.
/// Pista: `for i in 1..=n` incluye a `n`. Necesitas una variable `let mut`.
pub fn suma_hasta(n: u32) -> u32 {
    todo!()
}

/// Reto 7. Convierte un `u8` (0 a 255) en `i32` y réstale 300.
/// Pista: Rust no convierte tipos por su cuenta. Usa `i32::from(valor)`.
pub fn menos_300(valor: u8) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reto_1_doble() {
        assert_eq!(doble(4), 8);
        assert_eq!(doble(-3), -6);
    }

    #[test]
    fn reto_2_celsius() {
        assert!((celsius_a_fahrenheit(100.0) - 212.0).abs() < 1e-9);
        assert!((celsius_a_fahrenheit(-40.0) + 40.0).abs() < 1e-9);
    }

    #[test]
    fn reto_3_mayor_de_edad() {
        assert!(es_mayor_de_edad(18));
        assert!(es_mayor_de_edad(40));
        assert!(!es_mayor_de_edad(17));
    }

    #[test]
    fn reto_4_saludo() {
        assert_eq!(saludo("Ana"), "Hola, Ana");
    }

    #[test]
    fn reto_5_clasificar() {
        assert_eq!(clasificar(-5), "negativo");
        assert_eq!(clasificar(0), "cero");
        assert_eq!(clasificar(7), "positivo");
    }

    #[test]
    fn reto_6_suma_hasta() {
        assert_eq!(suma_hasta(0), 0);
        assert_eq!(suma_hasta(4), 10);
        assert_eq!(suma_hasta(100), 5050);
    }

    #[test]
    fn reto_7_menos_300() {
        assert_eq!(menos_300(255), -45);
        assert_eq!(menos_300(0), -300);
    }
}
