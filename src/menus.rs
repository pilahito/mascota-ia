//! Menús avanzados (0.7.0): lógica pura del menú radial, del menú
//! principal por secciones con buscador, de las acciones rápidas de la
//! burbuja y del menú de bandeja. La mascota sigue suelta por la
//! pantalla; los menús aparecen junto a ella y se cierran solos.

use crate::i18n::{t, Idioma};

/// Acciones que un menú puede disparar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accion {
    Hablar,
    Juegos,
    Tetris,
    Pong,
    Emociones,
    Mascotas,
    Conexiones,
    Clima,
    Ajustes,
    Panel,
    Pomodoro,
    Recordatorios,
    Actualizar,
    ClickThrough,
    Paseo,
    Tema,
    Cerrar,
}

impl Accion {
    pub fn clave(&self) -> &'static str {
        match self {
            Self::Hablar => "hablar",
            Self::Juegos => "juegos",
            Self::Tetris => "tetris",
            Self::Pong => "pong",
            Self::Emociones => "emociones",
            Self::Mascotas => "mascotas",
            Self::Conexiones => "conexiones",
            Self::Clima => "clima",
            Self::Ajustes => "ajustes",
            Self::Panel => "panel",
            Self::Pomodoro => "pomodoro",
            Self::Recordatorios => "recordatorios",
            Self::Actualizar => "actualizacion",
            Self::ClickThrough => "click_through_corto",
            Self::Paseo => "paseo",
            Self::Tema => "tema",
            Self::Cerrar => "cerrar",
        }
    }
    pub fn desde_clave(s: &str) -> Option<Self> {
        Some(match s.trim().to_lowercase().as_str() {
            "hablar" => Self::Hablar,
            "juegos" => Self::Juegos,
            "tetris" => Self::Tetris,
            "pong" => Self::Pong,
            "emociones" => Self::Emociones,
            "mascotas" => Self::Mascotas,
            "conexiones" => Self::Conexiones,
            "clima" => Self::Clima,
            "ajustes" => Self::Ajustes,
            "panel" => Self::Panel,
            "pomodoro" => Self::Pomodoro,
            "recordatorios" => Self::Recordatorios,
            "actualizar" | "actualizacion" => Self::Actualizar,
            "click-through" | "click_through" | "click_through_corto" => Self::ClickThrough,
            "paseo" => Self::Paseo,
            "tema" => Self::Tema,
            "cerrar" => Self::Cerrar,
            _ => return None,
        })
    }
    /// Sección del panel a la que lleva la acción, si lleva a alguna.
    pub fn seccion(&self) -> Option<&'static str> {
        Some(match self {
            Self::Mascotas => "mascota",
            Self::Emociones => "emociones",
            Self::Juegos | Self::Tetris | Self::Pong | Self::Pomodoro => "juegos",
            Self::Conexiones => "conexiones",
            Self::Clima => "clima",
            Self::Ajustes | Self::Actualizar | Self::Tema => "ajustes",
            Self::Recordatorios => "agente",
            _ => return None,
        })
    }
}

/// Una entrada de menú: acción, icono, atajo visible y sección.
#[derive(Clone, Copy, Debug)]
pub struct Entrada {
    pub accion: Accion,
    pub icono: &'static str,
    pub atajo: &'static str,
    pub seccion: &'static str,
}

const fn e(accion: Accion, icono: &'static str, atajo: &'static str, seccion: &'static str) -> Entrada {
    Entrada { accion, icono, atajo, seccion }
}

/// Catálogo completo para el buscador del menú principal.
pub const CATALOGO: &[Entrada] = &[
    e(Accion::Hablar, "💬", "H", "inicio"),
    e(Accion::Juegos, "🎮", "G", "juegos"),
    e(Accion::Tetris, "🧱", "T", "juegos"),
    e(Accion::Pong, "🏓", "P", "juegos"),
    e(Accion::Emociones, "♥", "E", "emociones"),
    e(Accion::Mascotas, "🐾", "1", "mascota"),
    e(Accion::Conexiones, "🔌", "C", "conexiones"),
    e(Accion::Clima, "☂", "W", "clima"),
    e(Accion::Ajustes, "⚙", "A", "ajustes"),
    e(Accion::Panel, "▢", "M", "inicio"),
    e(Accion::Pomodoro, "🍅", "", "juegos"),
    e(Accion::Recordatorios, "⏰", "R", "agente"),
    e(Accion::Actualizar, "⬆", "U", "ajustes"),
    e(Accion::ClickThrough, "👻", "F8", "ajustes"),
    e(Accion::Paseo, "🚶", "", "ajustes"),
    e(Accion::Tema, "🎨", "", "ajustes"),
    e(Accion::Cerrar, "✕", "Esc", "inicio"),
];

/// Las 8 acciones del anillo radial (clic derecho sobre la mascota).
pub const RADIAL: &[Entrada] = &[
    e(Accion::Hablar, "💬", "1", "inicio"),
    e(Accion::Juegos, "🎮", "2", "juegos"),
    e(Accion::Emociones, "♥", "3", "emociones"),
    e(Accion::Mascotas, "🐾", "4", "mascota"),
    e(Accion::Conexiones, "🔌", "5", "conexiones"),
    e(Accion::Clima, "☂", "6", "clima"),
    e(Accion::Ajustes, "⚙", "7", "ajustes"),
    e(Accion::Panel, "▢", "8", "inicio"),
];

/// Acciones rápidas de la burbuja.
pub const BURBUJA: &[Entrada] = &[
    e(Accion::Hablar, "💬", "H", "inicio"),
    e(Accion::Juegos, "🎮", "G", "juegos"),
    e(Accion::Clima, "☂", "W", "clima"),
    e(Accion::Panel, "▢", "M", "inicio"),
];

/// Entradas del menú de bandeja del sistema (si hay bandeja).
pub const BANDEJA: &[Entrada] = &[
    e(Accion::Hablar, "💬", "", "inicio"),
    e(Accion::Panel, "▢", "", "inicio"),
    e(Accion::Juegos, "🎮", "", "juegos"),
    e(Accion::Conexiones, "🔌", "", "conexiones"),
    e(Accion::ClickThrough, "👻", "", "ajustes"),
    e(Accion::Cerrar, "✕", "", "inicio"),
];

/// Secciones del menú principal, en orden.
pub const SECCIONES: &[(&str, &str)] = &[
    ("inicio", "⌂"),
    ("mascota", "🐾"),
    ("emociones", "♥"),
    ("agente", "🤖"),
    ("juegos", "🎮"),
    ("clima", "☂"),
    ("conexiones", "🔌"),
    ("ajustes", "⚙"),
];

const SUB_JUEGOS: &[Entrada] = &[
    e(Accion::Tetris, "🧱", "T", "juegos"),
    e(Accion::Pong, "🏓", "P", "juegos"),
    e(Accion::Pomodoro, "🍅", "", "juegos"),
];
const SUB_AJUSTES: &[Entrada] = &[
    e(Accion::Tema, "🎨", "", "ajustes"),
    e(Accion::ClickThrough, "👻", "F8", "ajustes"),
    e(Accion::Paseo, "🚶", "", "ajustes"),
    e(Accion::Actualizar, "⬆", "U", "ajustes"),
];

/// Submenú de una acción radial: opciones concretas o ninguna.
pub fn submenu(accion: Accion) -> &'static [Entrada] {
    match accion {
        Accion::Juegos => SUB_JUEGOS,
        Accion::Ajustes => SUB_AJUSTES,
        _ => &[],
    }
}

/// Posición del botón `i` del anillo radial alrededor de la mascota.
pub fn posicion_radial(i: usize, total: usize, centro: [f32; 2], radio: f32) -> [f32; 2] {
    let angulo = -std::f32::consts::FRAC_PI_2
        + (i as f32 / total.max(1) as f32) * std::f32::consts::TAU;
    [
        centro[0] + angulo.cos() * radio,
        centro[1] + angulo.sin() * radio,
    ]
}

/// Los menús se cierran solos si nadie los toca.
pub fn debe_cerrarse(abierto_hace_s: f64, limite_s: f64) -> bool {
    abierto_hace_s >= limite_s
}

/// Progreso de apertura suave 0→1 (ease-out) para animar menús.
pub fn apertura(segundos: f64) -> f32 {
    let p = (segundos / 0.22).clamp(0.0, 1.0) as f32;
    1.0 - (1.0 - p) * (1.0 - p)
}

fn normalizar(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            otro => otro,
        })
        .collect()
}

/// Buscador del menú principal: filtra por nombre en el idioma actual,
/// por clave interna y por atajo. Sin texto devuelve todo el catálogo.
pub fn buscar(consulta: &str, idioma: Idioma) -> Vec<Entrada> {
    let q = normalizar(consulta.trim());
    if q.is_empty() {
        return CATALOGO.to_vec();
    }
    CATALOGO
        .iter()
        .copied()
        .filter(|entrada| {
            normalizar(t(idioma, entrada.accion.clave())).contains(&q)
                || normalizar(entrada.accion.clave()).contains(&q)
                || entrada.atajo.to_lowercase() == q
                || normalizar(t(idioma, entrada.seccion)).contains(&q)
        })
        .collect()
}

/// Temas de la interfaz (burbuja, menús y panel comparten paleta).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tema {
    pub clave: &'static str,
    pub fondo: [u8; 4],
    pub tarjeta: [u8; 4],
    pub texto: [u8; 3],
    pub tenue: [u8; 3],
    pub acento: [u8; 3],
}

pub const TEMAS: &[Tema] = &[
    Tema { clave: "tema_oscuro", fondo: [13, 17, 28, 236], tarjeta: [24, 31, 48, 244], texto: [241, 245, 249], tenue: [148, 163, 184], acento: [45, 212, 191] },
    Tema { clave: "tema_claro", fondo: [248, 250, 252, 244], tarjeta: [226, 232, 240, 248], texto: [15, 23, 42], tenue: [100, 116, 139], acento: [13, 148, 136] },
    Tema { clave: "tema_rosa", fondo: [42, 16, 32, 238], tarjeta: [64, 24, 48, 246], texto: [253, 242, 248], tenue: [244, 168, 200], acento: [244, 114, 182] },
    Tema { clave: "tema_violeta", fondo: [24, 16, 44, 238], tarjeta: [40, 28, 72, 246], texto: [245, 243, 255], tenue: [178, 168, 224], acento: [167, 139, 250] },
    Tema { clave: "tema_bosque", fondo: [12, 30, 22, 238], tarjeta: [20, 48, 36, 246], texto: [240, 253, 244], tenue: [150, 200, 170], acento: [74, 222, 128] },
];

pub fn tema(clave: &str) -> Tema {
    TEMAS.iter().copied().find(|t| t.clave == clave).unwrap_or(TEMAS[0])
}

pub fn tema_siguiente(clave: &str) -> Tema {
    let i = TEMAS.iter().position(|t| t.clave == clave).unwrap_or(0);
    TEMAS[(i + 1) % TEMAS.len()]
}

/// Ruta de la bandera de acción externa (menú de bandeja / CLI
/// `mascota-ia accion <clave>`): la ventana la lee y la ejecuta.
pub fn ruta_accion() -> std::path::PathBuf {
    let base = std::env::var("XDG_STATE_HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
                .join(".local/state")
        });
    base.join("mascota-ia/accion")
}

pub fn pedir_accion(accion: Accion) -> std::io::Result<()> {
    let ruta = ruta_accion();
    if let Some(dir) = ruta.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(ruta, accion.clave())
}

/// Lee y consume la acción externa pendiente, si la hay.
pub fn accion_pendiente() -> Option<Accion> {
    let texto = std::fs::read_to_string(ruta_accion()).ok()?;
    let _ = std::fs::remove_file(ruta_accion());
    Accion::desde_clave(&texto)
}

/// Lanza el menú de bandeja con `yad --notification` si está instalado.
/// Sin yad no hay bandeja: se devuelve false y la app lo dice honesto
/// («Sin lectura» / no disponible), sin inventar un icono.
pub fn lanzar_bandeja(idioma: Idioma) -> bool {
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "mascota-ia".into());
    let menu: Vec<String> = BANDEJA
        .iter()
        .map(|entrada| {
            format!(
                "{} {}!{} accion {}",
                entrada.icono,
                t(idioma, entrada.accion.clave()),
                exe,
                entrada.accion.clave()
            )
        })
        .collect();
    std::process::Command::new("yad")
        .args([
            "--notification",
            "--image=face-smile",
            "--text=MascotaIA",
            &format!("--menu={}", menu.join("|")),
        ])
        .spawn()
        .is_ok()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn radial_ocho_alrededor() {
        assert_eq!(RADIAL.len(), 8);
        let centro = [200.0, 200.0];
        for i in 0..8 {
            let [x, y] = posicion_radial(i, 8, centro, 120.0);
            let d = ((x - 200.0).powi(2) + (y - 200.0).powi(2)).sqrt();
            assert!((d - 120.0).abs() < 0.5);
        }
        // El primero arriba del todo.
        let [x, y] = posicion_radial(0, 8, centro, 120.0);
        assert!((x - 200.0).abs() < 0.5 && y < 200.0);
    }

    #[test]
    fn buscador_en_tres_idiomas() {
        assert_eq!(buscar("", Idioma::Es).len(), CATALOGO.len());
        assert!(buscar("tetris", Idioma::Es).iter().any(|e| e.accion == Accion::Tetris));
        assert!(buscar("clima", Idioma::Es).iter().any(|e| e.accion == Accion::Clima));
        assert!(buscar("weather", Idioma::En).iter().any(|e| e.accion == Accion::Clima));
        assert!(!buscar("天气", Idioma::Zh).is_empty());
        assert!(buscar("zzz-no-existe", Idioma::Es).is_empty());
        // Sin acentos también encuentra.
        assert!(buscar("conexion", Idioma::Es).iter().any(|e| e.accion == Accion::Conexiones));
    }

    #[test]
    fn cierre_automatico_y_apertura() {
        assert!(!debe_cerrarse(3.0, 8.0));
        assert!(debe_cerrarse(8.0, 8.0));
        assert_eq!(apertura(0.0), 0.0);
        assert_eq!(apertura(1.0), 1.0);
        assert!(apertura(0.11) > 0.5);
    }

    #[test]
    fn temas_y_submenus() {
        assert_eq!(TEMAS.len(), 5);
        assert_eq!(tema("no-existe").clave, "tema_oscuro");
        assert_ne!(tema_siguiente("tema_oscuro").clave, "tema_oscuro");
        assert_eq!(submenu(Accion::Juegos).len(), 3);
        assert!(submenu(Accion::Hablar).is_empty());
        for entrada in CATALOGO {
            assert_eq!(Accion::desde_clave(entrada.accion.clave()), Some(entrada.accion));
        }
    }
}
