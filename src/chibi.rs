//! Botones kawaii sticker (0.9.0): iconos ilustrados propios para menú radial,
//! burbuja, panel y ajustes. Cada acción es un sticker anime brillante
//! con contorno blanco, sombreado, brillo cristal y rebote elástico.
//! Arte propio generado para MascotaIA; el dibujo vive en `main.rs`.
//! Desactivable en Ajustes («Botones chibi») para volver a los normales.

/// Carita que lleva el botón según su acción.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaraChibi {
    Feliz,
    Guino,
    Sorprendida,
    Dormida,
    Enamorada,
    Concentrada,
}

impl CaraChibi {
    /// Ojos como texto de apoyo (accesibilidad / vistas).
    pub fn ojos(&self) -> &'static str {
        match self {
            Self::Feliz => "◕‿◕",
            Self::Guino => "◕‿-",
            Self::Sorprendida => "◕o◕",
            Self::Dormida => "-‿-",
            Self::Enamorada => "♥‿♥",
            Self::Concentrada => "◕_◕",
        }
    }
}

/// Estilo pastel de un botón chibi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EstiloChibi {
    /// Fondo pastel del botón.
    pub pastel: [u8; 3],
    /// Borde / oreja del botón.
    pub borde: [u8; 3],
    /// Texto oscuro legible sobre el pastel.
    pub texto: [u8; 3],
    /// Colorete de las mejillas.
    pub mejilla: [u8; 3],
    pub cara: CaraChibi,
}

const TEXTO: [u8; 3] = [58, 42, 74];
const MEJILLA: [u8; 3] = [255, 150, 180];

const fn estilo(pastel: [u8; 3], borde: [u8; 3], cara: CaraChibi) -> EstiloChibi {
    EstiloChibi { pastel, borde, texto: TEXTO, mejilla: MEJILLA, cara }
}

/// Paleta pastel por acción/sección: cada botón tiene su color y su
/// carita, como las mascotas. Clave desconocida: rosa chibi por defecto.
pub fn estilo_para(clave: &str) -> EstiloChibi {
    match clave {
        "hablar" => estilo([255, 214, 232], [244, 114, 182], CaraChibi::Feliz),
        "juegos" | "tetris" => estilo([196, 240, 214], [52, 199, 123], CaraChibi::Guino),
        "pong" | "pomodoro" => estilo([255, 224, 178], [251, 146, 60], CaraChibi::Concentrada),
        "emociones" => estilo([255, 205, 220], [236, 72, 153], CaraChibi::Enamorada),
        "mascotas" | "mascota" => estilo([221, 214, 254], [139, 92, 246], CaraChibi::Feliz),
        "conexiones" | "agente" => estilo([191, 231, 255], [56, 150, 240], CaraChibi::Sorprendida),
        "clima" => estilo([186, 240, 253], [14, 165, 183], CaraChibi::Feliz),
        "ajustes" | "tema" | "actualizacion" => {
            estilo([233, 213, 255], [168, 85, 247], CaraChibi::Concentrada)
        }
        "panel" | "inicio" => estilo([254, 240, 180], [234, 179, 8], CaraChibi::Guino),
        "recordatorios" => estilo([255, 237, 213], [249, 115, 22], CaraChibi::Sorprendida),
        "click_through_corto" | "paseo" => {
            estilo([204, 251, 241], [20, 184, 166], CaraChibi::Dormida)
        }
        "cerrar" => estilo([254, 205, 211], [244, 63, 94], CaraChibi::Dormida),
        "tema_oscuro" => estilo([203, 213, 225], [100, 116, 139], CaraChibi::Dormida),
        "tema_claro" => estilo([255, 251, 220], [234, 179, 8], CaraChibi::Feliz),
        "tema_rosa" => estilo([255, 205, 220], [236, 72, 153], CaraChibi::Enamorada),
        "tema_violeta" => estilo([221, 214, 254], [139, 92, 246], CaraChibi::Guino),
        "tema_bosque" => estilo([187, 247, 208], [34, 197, 94], CaraChibi::Feliz),
        _ => estilo([255, 214, 232], [244, 114, 182], CaraChibi::Feliz),
    }
}

/// Rebote suave: escala del botón según el tiempo. En reposo respira
/// apenas (1.00–1.015), al pasar el ratón rebota más (hasta ~1.09) y
/// al pulsar se aplasta un poco (0.94), como una gomita kawaii.
pub fn rebote(tiempo_s: f64, encima: bool, pulsado: bool) -> f32 {
    if pulsado {
        return 0.94;
    }
    if encima {
        let onda = (tiempo_s * 9.0).sin().abs() as f32;
        1.03 + 0.06 * onda
    } else {
        1.0 + 0.015 * (tiempo_s * 2.2).sin().abs() as f32
    }
}

/// Desplazamiento vertical del rebote (px): sube al pasar el ratón.
pub fn salto(tiempo_s: f64, encima: bool, pulsado: bool) -> f32 {
    if pulsado {
        return 1.5;
    }
    if encima {
        -3.0 * (tiempo_s * 9.0).sin().abs() as f32
    } else {
        -0.8 * (tiempo_s * 2.2).sin().abs() as f32
    }
}

/// Brillo superior del botón (0–255): más luz al pasar el ratón.
pub fn brillo(encima: bool, pulsado: bool) -> u8 {
    if pulsado {
        70
    } else if encima {
        170
    } else {
        110
    }
}

/// Radio de esquina: muy redondito, casi pastilla.
pub fn radio(altura: f32) -> f32 {
    (altura * 0.5).clamp(10.0, 26.0)
}

/// Aclara un color hacia blanco (para el hover pastel).
pub fn aclarar(color: [u8; 3], cantidad: f32) -> [u8; 3] {
    let c = cantidad.clamp(0.0, 1.0);
    color.map(|v| (v as f32 + (255.0 - v as f32) * c).round() as u8)
}


/// PNG del sticker kawaii ilustrado de una acción, incrustado en el
/// binario. Arte propio generado para MascotaIA (ver CREDITOS.md).
pub fn icono_png(clave: &str) -> Option<&'static [u8]> {
    Some(match clave {
        "hablar" => include_bytes!("../assets/iconos-kawaii/hablar.png"),
        "juegos" => include_bytes!("../assets/iconos-kawaii/juegos.png"),
        "emociones" => include_bytes!("../assets/iconos-kawaii/emociones.png"),
        "mascotas" | "mascota" => include_bytes!("../assets/iconos-kawaii/mascotas.png"),
        "conexiones" => include_bytes!("../assets/iconos-kawaii/conexiones.png"),
        "clima" => include_bytes!("../assets/iconos-kawaii/clima.png"),
        "ajustes" => include_bytes!("../assets/iconos-kawaii/ajustes.png"),
        "panel" => include_bytes!("../assets/iconos-kawaii/panel.png"),
        "tetris" => include_bytes!("../assets/iconos-kawaii/tetris.png"),
        "pong" => include_bytes!("../assets/iconos-kawaii/pong.png"),
        "pomodoro" => include_bytes!("../assets/iconos-kawaii/pomodoro.png"),
        "recordatorios" => include_bytes!("../assets/iconos-kawaii/recordatorios.png"),
        "actualizacion" | "actualizar" => include_bytes!("../assets/iconos-kawaii/actualizacion.png"),
        "click_through_corto" | "click-through" => include_bytes!("../assets/iconos-kawaii/click_through_corto.png"),
        "paseo" => include_bytes!("../assets/iconos-kawaii/paseo.png"),
        "tema" | "tema_oscuro" | "tema_claro" | "tema_rosa" | "tema_violeta" | "tema_bosque" => include_bytes!("../assets/iconos-kawaii/tema.png"),
        "cerrar" => include_bytes!("../assets/iconos-kawaii/cerrar.png"),
        "inicio" => include_bytes!("../assets/iconos-kawaii/inicio.png"),
        "agente" => include_bytes!("../assets/iconos-kawaii/agente.png"),
        _ => include_bytes!("../assets/iconos-kawaii/magia.png"),
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_accion_su_pastel_y_cara() {
        let claves = [
            "hablar", "juegos", "emociones", "mascotas", "conexiones", "clima", "ajustes",
            "panel",
        ];
        let mut pasteles = Vec::new();
        for clave in claves {
            let e = estilo_para(clave);
            assert!(!pasteles.contains(&e.pastel), "pastel repetido en {clave}");
            pasteles.push(e.pastel);
            // Pastel de verdad: claro, para que el texto oscuro se lea.
            let luminancia = e.pastel.iter().map(|v| *v as u32).sum::<u32>() / 3;
            assert!(luminancia > 180, "{clave} no es pastel");
            assert!(!e.cara.ojos().is_empty());
        }
        assert_eq!(estilo_para("emociones").cara, CaraChibi::Enamorada);
        assert_eq!(estilo_para("no-existe").cara, CaraChibi::Feliz);
        assert_ne!(estilo_para("tema_rosa").pastel, estilo_para("tema_bosque").pastel);
    }

    #[test]
    fn stickers_kawaii_ilustrados_para_cada_accion() {
        for clave in ["hablar","juegos","emociones","mascotas","conexiones","clima","ajustes","panel","tetris","pong","pomodoro","recordatorios","actualizacion","click_through_corto","paseo","tema","cerrar","inicio","agente"] {
            let png = icono_png(clave).expect(clave);
            assert!(png.len() > 40_000, "{clave} demasiado pequeño para un sticker detallado");
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "{clave} no es PNG");
        }
    }

    #[test]
    fn rebote_suave_y_acotado() {
        for t in [0.0, 0.3, 1.0, 2.7, 10.0] {
            let reposo = rebote(t, false, false);
            assert!((1.0..=1.02).contains(&reposo), "reposo {reposo}");
            let encima = rebote(t, true, false);
            assert!((1.03..=1.10).contains(&encima), "encima {encima}");
            assert!(salto(t, true, false) <= 0.0);
        }
        assert_eq!(rebote(0.0, true, true), 0.94);
        assert!(brillo(true, false) > brillo(false, false));
        assert!(brillo(false, true) < brillo(false, false));
        assert_eq!(radio(34.0), 17.0);
        assert_eq!(aclarar([0, 128, 255], 1.0), [255, 255, 255]);
        assert_eq!(aclarar([10, 20, 30], 0.0), [10, 20, 30]);
    }
}
