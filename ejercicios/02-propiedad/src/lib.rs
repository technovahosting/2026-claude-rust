//! Lección 3: propiedad y préstamos. Fíjate en la firma de cada función: ahí está la lección.
//!
//! Cambia cada `todo!()` por tu código y ejecuta `cargo test`.
//! No cambies las firmas ni las pruebas. No hace falta ningún `.clone()`.

/// Reto 1. Cuenta las letras de un texto prestado (`&str`: solo se mira).
/// Pista: `texto.len()` cuenta bytes y «año» ocupa 4. Usa `texto.chars().count()`.
pub fn letras(texto: &str) -> usize {
    todo!()
}

/// Reto 2. Añade un "!" al final del texto. Lo recibe prestado para cambiarlo (`&mut`).
/// Pista: `texto.push('!')`. No devuelve nada: cambia el original.
pub fn gritar(texto: &mut String) {
    todo!()
}

/// Reto 3. Recibe el `String` entero (se queda con él) y devuelve otro con "Hola, " delante.
/// Quien llama ya no puede usar su variable: la entregó.
pub fn con_saludo(nombre: String) -> String {
    todo!()
}

/// Reto 4. Devuelve la primera palabra. Si no hay ninguna, devuelve "".
/// El resultado es un trozo prestado del mismo texto: no se copia nada.
/// Pista: `texto.split_whitespace().next()` da un `Option<&str>`; termina con `.unwrap_or("")`.
pub fn primera_palabra(texto: &str) -> &str {
    todo!()
}

/// Reto 5. Devuelve el más largo de los dos textos (si empatan, el primero).
/// `'a` le dice al compilador: «el resultado vive tanto como los dos parámetros».
/// Pista: compara con `letras(a)` y `letras(b)`.
pub fn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

/// Reto 6. Suma los precios. `&[u32]` es una vista prestada de una lista.
/// Pista: `precios.iter().sum()`.
pub fn total(precios: &[u32]) -> u32 {
    todo!()
}

/// Reto 7. Quita el último elemento de la lista y lo devuelve (o `None` si está vacía).
/// Pista: `Vec` ya tiene un método que hace justo eso.
pub fn quitar_ultimo(lista: &mut Vec<u32>) -> Option<u32> {
    todo!()
}

/// Reto 8. Duplica cada número de la lista, en su sitio.
/// Pista: `for n in lista.iter_mut() { *n = ...; }`. El `*` llega al valor detrás del préstamo.
pub fn duplicar_todos(lista: &mut [u32]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reto_1_letras() {
        assert_eq!(letras("hola"), 4);
        assert_eq!(letras("año"), 3);
        assert_eq!(letras(""), 0);
    }

    #[test]
    fn reto_2_gritar() {
        let mut texto = String::from("fuego");
        gritar(&mut texto);
        gritar(&mut texto);
        assert_eq!(texto, "fuego!!");
    }

    #[test]
    fn reto_3_con_saludo() {
        let nombre = String::from("Ana");
        let saludo = con_saludo(nombre);
        // Aquí `nombre` ya no existe: se movió dentro de la función.
        assert_eq!(saludo, "Hola, Ana");
    }

    #[test]
    fn reto_4_primera_palabra() {
        let frase = String::from("  rust es exigente ");
        assert_eq!(primera_palabra(&frase), "rust");
        assert_eq!(primera_palabra("sola"), "sola");
        assert_eq!(primera_palabra("   "), "");
        // `frase` sigue siendo nuestra: solo la prestamos.
        assert_eq!(frase.len(), 19);
    }

    #[test]
    fn reto_5_mas_largo() {
        assert_eq!(mas_largo("sol", "luna"), "luna");
        assert_eq!(mas_largo("marte", "sol"), "marte");
        assert_eq!(mas_largo("uno", "dos"), "uno");
    }

    #[test]
    fn reto_6_total() {
        let precios = vec![1500, 500, 1200];
        assert_eq!(total(&precios), 3200);
        assert_eq!(total(&[]), 0);
        assert_eq!(precios.len(), 3);
    }

    #[test]
    fn reto_7_quitar_ultimo() {
        let mut lista = vec![1, 2, 3];
        assert_eq!(quitar_ultimo(&mut lista), Some(3));
        assert_eq!(lista, vec![1, 2]);
        let mut vacia: Vec<u32> = Vec::new();
        assert_eq!(quitar_ultimo(&mut vacia), None);
    }

    #[test]
    fn reto_8_duplicar_todos() {
        let mut lista = vec![1, 2, 3];
        duplicar_todos(&mut lista);
        assert_eq!(lista, vec![2, 4, 6]);
    }
}
