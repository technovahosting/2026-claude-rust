//! Lección 7: `async`, `.await`, `tokio::join!`, `tokio::spawn` y tiempo límite.
//!
//! Cambia cada `todo!()` por tu código y ejecuta `cargo test`.
//! La primera vez, cargo descarga Tokio: hace falta internet.
//! Las pruebas pausan el reloj: una espera de 300 ms no tarda nada, pero se mide igual.

use std::time::Duration;

use tokio::task::JoinError;
use tokio::time::sleep;

/// Ya está hecha: simula un trabajo lento (una consulta, una descarga).
/// Mientras «duerme», el hilo queda libre para otras tareas.
pub async fn preparar(nombre: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{nombre} listo")
}

/// Ya está hecha: tarda 100 ms y devuelve el doble.
pub async fn doble_lento(n: u64) -> u64 {
    sleep(Duration::from_millis(100)).await;
    n * 2
}

/// Reto 1. Prepara "café" (200 ms) y después "pan" (300 ms), uno tras otro.
/// Devuelve los dos textos en ese orden. Debe tardar 500 ms.
/// Pista: una función `async` no hace nada hasta que le pones `.await`.
pub async fn en_fila() -> Vec<String> {
    todo!()
}

/// Reto 2. Prepara "café" (200 ms) y "pan" (300 ms) a la vez. Debe tardar 300 ms, no 500.
/// Pista: `tokio::join!(tarea_a, tarea_b)` espera a las dos y devuelve una tupla.
pub async fn a_la_vez() -> (String, String) {
    todo!()
}

/// Reto 3. Lanza una tarea por número con `tokio::spawn(doble_lento(n))` y suma los resultados.
/// Con tres números debe tardar 100 ms, no 300.
/// Pistas: primero lanza todas y guarda los «handles» en un `Vec`; después espera cada uno.
/// Esperar un handle da un `Result`: la tarea pudo fallar. Usa `?`, no `unwrap()`.
pub async fn suma_de_dobles(numeros: Vec<u64>) -> Result<u64, JoinError> {
    todo!()
}

/// Reto 4. Ejecuta `preparar("informe", ms_trabajo)` con un límite de `ms_limite`.
/// Si termina a tiempo devuelve `Some(texto)`; si no, `None`.
/// Pista: `tokio::time::timeout(duracion, tarea).await` da un `Result`; `.ok()` lo pasa a `Option`.
pub async fn con_limite(ms_trabajo: u64, ms_limite: u64) -> Option<String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Instant;

    fn entre(inicio: Instant, minimo: u64, maximo: u64) -> bool {
        let pasaron = inicio.elapsed();
        pasaron >= Duration::from_millis(minimo) && pasaron < Duration::from_millis(maximo)
    }

    #[tokio::test(start_paused = true)]
    async fn reto_1_en_fila() {
        let inicio = Instant::now();
        assert_eq!(en_fila().await, vec!["café listo", "pan listo"]);
        assert!(entre(inicio, 500, 600), "debe tardar 500 ms: uno tras otro");
    }

    #[tokio::test(start_paused = true)]
    async fn reto_2_a_la_vez() {
        let inicio = Instant::now();
        let (cafe, pan) = a_la_vez().await;
        assert_eq!(cafe, "café listo");
        assert_eq!(pan, "pan listo");
        assert!(entre(inicio, 300, 400), "debe tardar 300 ms: los dos a la vez");
    }

    #[tokio::test(start_paused = true)]
    async fn reto_3_suma_de_dobles() {
        let inicio = Instant::now();
        let suma = suma_de_dobles(vec![1, 2, 3]).await.expect("ninguna tarea falla");
        assert_eq!(suma, 12);
        assert!(entre(inicio, 100, 200), "debe tardar 100 ms: todas las tareas a la vez");
    }

    #[tokio::test(start_paused = true)]
    async fn reto_4_con_limite() {
        assert_eq!(con_limite(50, 100).await, Some(String::from("informe listo")));
        assert_eq!(con_limite(500, 100).await, None);
    }
}
