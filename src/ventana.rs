//! Lógica pura de la ventana mascota suelta (0.6.0): sin pestaña ni
//! panel visible al abrir, solo la mascota flotando por la pantalla.
//! El panel crece la ventana al abrirlo y la encoge al cerrarlo.

/// Tamaño de la ventana según el modo. En modo mascota suelta solo
/// cabe la mascota y su burbuja pequeña; con panel, la ventana crece.
pub fn tamano_ventana(panel_abierto: bool, tamano_mascota: f32) -> [f32; 2] {
    if panel_abierto {
        [420.0, 720.0]
    } else {
        let lado = tamano_mascota.clamp(140.0, 340.0);
        [(lado + 90.0).max(320.0), lado + 170.0]
    }
}

/// Posición de paseo por el borde inferior de la pantalla: va de una
/// esquina a otra y se queda sentada un rato en cada esquina.
/// Devuelve (x, y) de la esquina superior izquierda de la ventana.
pub fn posicion_paseo(tiempo_s: f64, monitor: [f32; 2], ventana: [f32; 2]) -> [f32; 2] {
    let recorrido = (monitor[0] - ventana[0] - 16.0).max(0.0);
    // Seno suavizado: se detiene en los extremos (las esquinas).
    let fase = (tiempo_s * 0.045).sin();
    let suave = fase * fase * fase; // más tiempo cerca de las esquinas
    let x = 8.0 + (suave as f32 * 0.5 + 0.5) * recorrido;
    let y = (monitor[1] - ventana[1] - 8.0).max(0.0);
    [x, y]
}

/// ¿Está sentada en una esquina ahora mismo?
pub fn en_esquina(tiempo_s: f64) -> bool {
    (tiempo_s * 0.045).sin().abs() > 0.93
}

/// Ruta del fichero bandera para alternar click-through desde fuera
/// (atajo de Hyprland `mascota-ia interactuar`), porque con el
/// click-through activo la ventana no recibe teclas ni clics.
pub fn ruta_bandera_interactuar() -> std::path::PathBuf {
    let base = std::env::var("XDG_STATE_HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
                .join(".local/state")
        });
    base.join("mascota-ia/interactuar")
}

/// Lee la bandera: `true` = se puede interactuar (sin click-through).
/// Sin fichero, se puede interactuar.
pub fn interactuar_activado() -> bool {
    match std::fs::read_to_string(ruta_bandera_interactuar()) {
        Ok(s) => s.trim() != "0",
        Err(_) => true,
    }
}

/// Fija la bandera a un valor concreto.
pub fn fijar_interactuar(valor: bool) -> std::io::Result<()> {
    let ruta = ruta_bandera_interactuar();
    if let Some(dir) = ruta.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(ruta, if valor { "1" } else { "0" })
}

/// Alterna la bandera y devuelve el nuevo valor.
pub fn alternar_interactuar() -> std::io::Result<bool> {
    let nuevo = !interactuar_activado();
    let ruta = ruta_bandera_interactuar();
    if let Some(dir) = ruta.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(ruta, if nuevo { "1" } else { "0" })?;
    Ok(nuevo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn al_abrir_solo_mascota_suelta() {
        // Sin panel: ventana pequeña, solo mascota + burbuja.
        let suelta = tamano_ventana(false, 240.0);
        assert_eq!(suelta, [330.0, 410.0]);
        // Con panel crece; al cerrarlo vuelve a la suelta.
        assert_eq!(tamano_ventana(true, 240.0), [420.0, 720.0]);
        assert!(tamano_ventana(false, 340.0)[1] < tamano_ventana(true, 340.0)[1]);
    }

    #[test]
    fn paseo_por_esquinas_del_monitor() {
        let monitor = [1920.0, 1080.0];
        let ventana = tamano_ventana(false, 240.0);
        for t in [0.0, 10.0, 35.0, 70.0, 105.0] {
            let [x, y] = posicion_paseo(t, monitor, ventana);
            assert!(x >= 0.0 && x + ventana[0] <= monitor[0], "x={x} t={t}");
            assert_eq!(y, 1080.0 - ventana[1] - 8.0);
        }
        // En algún momento está en una esquina y en otro paseando.
        assert!((0..200).any(|i| en_esquina(i as f64)));
        assert!((0..200).any(|i| !en_esquina(i as f64)));
    }
}
