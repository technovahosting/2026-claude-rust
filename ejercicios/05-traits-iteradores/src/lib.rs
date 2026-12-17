//! Lección 6: traits, genéricos, colecciones e iteradores.
//!
//! Cambia cada `todo!()` por tu código y ejecuta `cargo test`.
//! Regla del ejercicio: en los retos 5 a 9 no escribas ningún `for`. Usa iteradores.

use std::collections::HashMap;

/// Un trait es una lista de métodos que un tipo promete tener (parecido a una interfaz).
pub trait Describir {
    fn describir(&self) -> String;
}

pub struct Libro {
    pub titulo: String,
    pub paginas: u32,
}

pub struct Cancion {
    pub titulo: String,
    pub segundos: u32,
}

/// Reto 1. Devuelve "Libro: Rayuela (600 páginas)".
impl Describir for Libro {
    fn describir(&self) -> String {
        todo!()
    }
}

/// Reto 2. Devuelve "Canción: Alfonsina (4:05)": minutos, dos puntos y segundos con dos cifras.
/// Pista: `{:02}` dentro de `format!` rellena con ceros a la izquierda.
impl Describir for Cancion {
    fn describir(&self) -> String {
        todo!()
    }
}

/// Reto 3. Función genérica: acepta una lista de cualquier tipo `T` que cumpla `Describir`.
/// Pista: `cosas.iter().map(|c| c.describir()).collect()`.
pub fn describir_todos<T: Describir>(cosas: &[T]) -> Vec<String> {
    todo!()
}

/// Reto 4. El mayor de una lista de cualquier tipo que se pueda comparar y copiar.
/// Devuelve `None` si la lista está vacía.
/// Pista: empieza con `let mut mayor = *lista.first()?;` y recorre el resto con un `for`.
pub fn mayor<T: PartialOrd + Copy>(lista: &[T]) -> Option<T> {
    todo!()
}

/// Reto 5. Suma solo los números pares.
/// Pista: `.iter().filter(|n| *n % 2 == 0).sum()`.
pub fn suma_de_pares(numeros: &[i32]) -> i32 {
    todo!()
}

/// Reto 6. Devuelve los nombres en mayúsculas.
/// Pista: `.map(|n| n.to_uppercase())` y `.collect()`.
pub fn en_mayusculas(nombres: &[&str]) -> Vec<String> {
    todo!()
}

/// Reto 7. Convierte cada texto en número y descarta los que no lo son.
/// Pista: `.filter_map(|t| t.parse().ok())`.
pub fn solo_numeros(textos: &[&str]) -> Vec<i32> {
    todo!()
}

/// Reto 8. Convierte todos los textos en números. Si uno falla, devuelve ese error.
/// Pista: `collect()` también sabe construir un `Result<Vec<i32>, _>`.
pub fn todos_o_error(textos: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
    todo!()
}

/// Reto 9. El título del libro más largo, o `None` si no hay libros.
/// Pista: `.iter().max_by_key(|l| l.paginas)` da un `Option<&Libro>`; sigue con `.map(...)`.
/// El resultado es un `&str` prestado de la lista: no hace falta copiar el título.
pub fn libro_mas_largo(libros: &[Libro]) -> Option<&str> {
    todo!()
}

/// Reto 10. Cuenta cuántas veces aparece cada palabra (en minúsculas).
/// Pista: aquí sí va un `for`. `*mapa.entry(clave).or_insert(0) += 1;` suma uno, exista o no la clave.
pub fn contar_palabras(texto: &str) -> HashMap<String, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn libro(titulo: &str, paginas: u32) -> Libro {
        Libro { titulo: titulo.to_string(), paginas }
    }

    #[test]
    fn reto_1_libro() {
        assert_eq!(libro("Rayuela", 600).describir(), "Libro: Rayuela (600 páginas)");
    }

    #[test]
    fn reto_2_cancion() {
        let c = Cancion { titulo: String::from("Alfonsina"), segundos: 245 };
        assert_eq!(c.describir(), "Canción: Alfonsina (4:05)");
    }

    #[test]
    fn reto_3_describir_todos() {
        let libros = vec![libro("A", 1), libro("B", 2)];
        assert_eq!(describir_todos(&libros), vec!["Libro: A (1 páginas)", "Libro: B (2 páginas)"]);
    }

    #[test]
    fn reto_4_mayor() {
        assert_eq!(mayor(&[3, 9, 2]), Some(9));
        assert_eq!(mayor(&[1.5, 0.2]), Some(1.5));
        assert_eq!(mayor(&['a', 'z', 'm']), Some('z'));
        let vacia: [i32; 0] = [];
        assert_eq!(mayor(&vacia), None);
    }

    #[test]
    fn reto_5_suma_de_pares() {
        assert_eq!(suma_de_pares(&[1, 2, 3, 4, -6]), 0);
        assert_eq!(suma_de_pares(&[2, 4]), 6);
        assert_eq!(suma_de_pares(&[]), 0);
    }

    #[test]
    fn reto_6_en_mayusculas() {
        assert_eq!(en_mayusculas(&["ana", "luz"]), vec!["ANA", "LUZ"]);
    }

    #[test]
    fn reto_7_solo_numeros() {
        assert_eq!(solo_numeros(&["1", "dos", "3", ""]), vec![1, 3]);
    }

    #[test]
    fn reto_8_todos_o_error() {
        assert_eq!(todos_o_error(&["1", "2"]), Ok(vec![1, 2]));
        assert!(todos_o_error(&["1", "dos"]).is_err());
    }

    #[test]
    fn reto_9_libro_mas_largo() {
        let libros = vec![libro("Corto", 90), libro("Largo", 900), libro("Medio", 300)];
        assert_eq!(libro_mas_largo(&libros), Some("Largo"));
        assert_eq!(libro_mas_largo(&[]), None);
    }

    #[test]
    fn reto_10_contar_palabras() {
        let cuenta = contar_palabras("Rust es Rust y PHP es PHP");
        assert_eq!(cuenta.get("rust"), Some(&2));
        assert_eq!(cuenta.get("es"), Some(&2));
        assert_eq!(cuenta.get("y"), Some(&1));
        assert_eq!(cuenta.get("java"), None);
        assert_eq!(cuenta.len(), 4);
    }
}
