//! Modelo de datos compartido entre la ventana y el servidor MCP.
//! Todo es local: un fichero JSON en el directorio de estado XDG.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn ahora_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Directorio de estado: $XDG_STATE_HOME/mascota-ia o ~/.local/state/mascota-ia.
/// La variable MASCOTA_IA_ESTADO permite apuntar a otro sitio (pruebas).
pub fn directorio_estado() -> PathBuf {
    if let Ok(p) = std::env::var("MASCOTA_IA_ESTADO") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    if let Ok(x) = std::env::var("XDG_STATE_HOME") {
        if !x.trim().is_empty() {
            return PathBuf::from(x).join("mascota-ia");
        }
    }
    let casa = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(casa).join(".local/state/mascota-ia")
}

pub fn ruta_estado() -> PathBuf {
    directorio_estado().join("estado.json")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoAgente {
    Trabajando,
    Esperando,
    Error,
    Reposo,
    Terminado,
}

impl EstadoAgente {
    pub fn desde_texto(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "trabajando" | "working" | "ocupado" | "busy" => Some(Self::Trabajando),
            "esperando" | "waiting" | "espera" | "needs_input" | "necesita_respuesta" => {
                Some(Self::Esperando)
            }
            "error" | "fallo" | "failed" => Some(Self::Error),
            "reposo" | "idle" | "inactivo" | "dormido" => Some(Self::Reposo),
            "terminado" | "done" | "completado" | "finished" => Some(Self::Terminado),
            _ => None,
        }
    }
    pub fn clave(&self) -> &'static str {
        match self {
            Self::Trabajando => "trabajando",
            Self::Esperando => "esperando",
            Self::Error => "error",
            Self::Reposo => "reposo",
            Self::Terminado => "terminado",
        }
    }
}

/// Agentes conocidos. «agy» es el CLI de Google Antigravity.
pub const AGENTES: &[(&str, &str)] = &[
    ("claude", "Claude"),
    ("agy", "agy (Google Antigravity)"),
    ("codex", "Codex"),
    ("gemini", "Gemini CLI"),
    ("cursor", "Cursor"),
    ("opencode", "OpenCode"),
    ("otro", "Otro agente MCP"),
];

pub fn nombre_agente(clave: &str) -> String {
    AGENTES
        .iter()
        .find(|(k, _)| *k == clave)
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| clave.to_string())
}

pub fn agente_valido(clave: &str) -> bool {
    AGENTES.iter().any(|(k, _)| *k == clave)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Uso {
    pub tokens_entrada: Option<u64>,
    pub tokens_salida: Option<u64>,
    pub tokens_total: Option<u64>,
    /// Quién lo contó (p. ej. «Claude por MCP»). Nunca se inventa.
    pub fuente: String,
    pub actualizado_unix: i64,
}

impl Uso {
    pub fn total(&self) -> Option<u64> {
        self.tokens_total.or_else(|| match (self.tokens_entrada, self.tokens_salida) {
            (Some(e), Some(s)) => Some(e + s),
            (Some(e), None) => Some(e),
            (None, Some(s)) => Some(s),
            (None, None) => None,
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recordatorio {
    pub id: u64,
    pub texto: String,
    pub vence_unix: i64,
    pub creado_unix: i64,
    pub avisado: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Estado {
    pub agente: String,
    pub estado: EstadoAgente,
    pub mensaje: String,
    pub tarea: String,
    pub actualizado_unix: i64,
    /// Fuente del último aviso: «MCP», «manual»…
    pub fuente: String,
    pub uso: Option<Uso>,
    pub recordatorios: Vec<Recordatorio>,
    pub siguiente_id: u64,
}

impl Default for Estado {
    fn default() -> Self {
        Self {
            agente: "claude".into(),
            estado: EstadoAgente::Reposo,
            mensaje: String::new(),
            tarea: String::new(),
            actualizado_unix: 0,
            fuente: String::new(),
            uso: None,
            recordatorios: Vec::new(),
            siguiente_id: 1,
        }
    }
}

impl Estado {
    pub fn cargar() -> Self {
        Self::cargar_de(&ruta_estado())
    }
    pub fn cargar_de(ruta: &std::path::Path) -> Self {
        std::fs::read_to_string(ruta)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }
    pub fn guardar(&self) -> std::io::Result<()> {
        self.guardar_en(&ruta_estado())
    }
    /// Escritura atómica: temporal + renombrar, para que la ventana
    /// nunca lea un JSON a medias mientras el MCP escribe.
    pub fn guardar_en(&self, ruta: &std::path::Path) -> std::io::Result<()> {
        if let Some(dir) = ruta.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = ruta.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self).unwrap_or_default())?;
        std::fs::rename(&tmp, ruta)
    }
    pub fn aplicar_aviso(&mut self, agente: &str, estado: EstadoAgente, mensaje: &str, tarea: &str) {
        self.agente = agente.to_string();
        self.estado = estado;
        self.mensaje = mensaje.chars().take(280).collect();
        self.tarea = tarea.chars().take(160).collect();
        self.actualizado_unix = ahora_unix();
        self.fuente = "MCP".into();
    }
    pub fn anadir_recordatorio(&mut self, texto: &str, minutos: u64) -> u64 {
        let id = self.siguiente_id;
        self.siguiente_id += 1;
        let ahora = ahora_unix();
        self.recordatorios.push(Recordatorio {
            id,
            texto: texto.chars().take(200).collect(),
            vence_unix: ahora + (minutos as i64) * 60,
            creado_unix: ahora,
            avisado: false,
        });
        id
    }
    /// Recordatorios vencidos aún no avisados; los marca como avisados.
    pub fn vencidos(&mut self, ahora: i64) -> Vec<Recordatorio> {
        let mut fuera = Vec::new();
        for r in &mut self.recordatorios {
            if !r.avisado && r.vence_unix <= ahora {
                r.avisado = true;
                fuera.push(r.clone());
            }
        }
        fuera
    }
    pub fn limpiar_avisados(&mut self) {
        self.recordatorios.retain(|r| !r.avisado);
    }
}

/// Formatea un instante unix como «2026-12-19 20:41» en hora local.
/// El desplazamiento local se lee de `date +%z` una sola vez; si falla, UTC.
pub fn formatear_hora(unix: i64) -> String {
    use std::sync::OnceLock;
    static DESPLAZAMIENTO: OnceLock<i64> = OnceLock::new();
    let desp = *DESPLAZAMIENTO.get_or_init(|| {
        std::process::Command::new("date")
            .arg("+%z")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| {
                let s = s.trim();
                if s.len() == 5 {
                    let signo = if s.starts_with('-') { -1 } else { 1 };
                    let h: i64 = s[1..3].parse().ok()?;
                    let m: i64 = s[3..5].parse().ok()?;
                    Some(signo * (h * 3600 + m * 60))
                } else {
                    None
                }
            })
            .unwrap_or(0)
    });
    formatear_hora_con_desplazamiento(unix, desp)
}

pub fn formatear_hora_con_desplazamiento(unix: i64, desplazamiento: i64) -> String {
    let t = unix + desplazamiento;
    let dias = t.div_euclid(86_400);
    let resto = t.rem_euclid(86_400);
    let (h, mi) = (resto / 3600, (resto % 3600) / 60);
    // Algoritmo civil de Howard Hinnant.
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}")
}

pub fn hace_cuanto(unix: i64, ahora: i64) -> String {
    if unix <= 0 {
        return "sin lectura".into();
    }
    let dif = (ahora - unix).max(0);
    if dif < 60 {
        "ahora mismo".into()
    } else if dif < 3600 {
        format!("hace {} min", dif / 60)
    } else if dif < 86_400 {
        format!("hace {} h", dif / 3600)
    } else {
        format!("hace {} días", dif / 86_400)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn estados_desde_texto() {
        assert_eq!(EstadoAgente::desde_texto("Trabajando"), Some(EstadoAgente::Trabajando));
        assert_eq!(EstadoAgente::desde_texto("waiting"), Some(EstadoAgente::Esperando));
        assert_eq!(EstadoAgente::desde_texto("inventado"), None);
    }

    #[test]
    fn agy_es_agente_conocido() {
        assert!(agente_valido("agy"));
        assert!(nombre_agente("agy").contains("Antigravity"));
        assert!(!agente_valido("no-existe"));
    }

    #[test]
    fn uso_total_suma() {
        let u = Uso {
            tokens_entrada: Some(100),
            tokens_salida: Some(40),
            tokens_total: None,
            fuente: "prueba".into(),
            actualizado_unix: 1,
        };
        assert_eq!(u.total(), Some(140));
    }

    #[test]
    fn recordatorio_vence_una_vez() {
        let mut e = Estado::default();
        e.anadir_recordatorio("Descansa", 1);
        let vence = e.recordatorios[0].vence_unix;
        assert_eq!(e.vencidos(vence - 1).len(), 0);
        assert_eq!(e.vencidos(vence).len(), 1);
        assert_eq!(e.vencidos(vence + 60).len(), 0);
        e.limpiar_avisados();
        assert!(e.recordatorios.is_empty());
    }

    #[test]
    fn hora_formateada() {
        // 2026-12-19 19:41:00 UTC = 1797709260
        assert_eq!(formatear_hora_con_desplazamiento(1_797_709_260, 0), "2026-12-19 19:41");
        assert_eq!(formatear_hora_con_desplazamiento(1_797_709_260, 3600), "2026-12-19 20:41");
        assert_eq!(formatear_hora_con_desplazamiento(0, 0), "1970-01-01 00:00");
    }

    #[test]
    fn guardar_y_cargar() {
        let dir = std::env::temp_dir().join(format!("mascota-ia-prueba-{}", std::process::id()));
        let ruta = dir.join("estado.json");
        let mut e = Estado::default();
        e.aplicar_aviso("agy", EstadoAgente::Trabajando, "Compilando", "MascotaIA");
        e.guardar_en(&ruta).unwrap();
        let leido = Estado::cargar_de(&ruta);
        assert_eq!(leido.agente, "agy");
        assert_eq!(leido.estado, EstadoAgente::Trabajando);
        let _ = std::fs::remove_dir_all(dir);
    }
}
