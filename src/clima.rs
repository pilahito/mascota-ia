//! Clima y hora local vivos. La ubicación la configura el usuario a
//! mano (nunca se rastrea sin permiso) y la fuente es Open-Meteo,
//! gratuita y sin clave. Todo desactivable; sin datos, «Sin lectura».

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clima {
    Despejado,
    Nublado,
    Lluvia,
    Tormenta,
    Nieve,
    Niebla,
    SinLectura,
}

impl Clima {
    /// Códigos WMO de Open-Meteo.
    pub fn desde_codigo(codigo: i64) -> Self {
        match codigo {
            0 | 1 => Self::Despejado,
            2 | 3 => Self::Nublado,
            45 | 48 => Self::Niebla,
            51 | 53 | 55 | 56 | 57 | 61 | 63 | 65 | 66 | 67 | 80 | 81 | 82 => Self::Lluvia,
            71 | 73 | 75 | 77 | 85 | 86 => Self::Nieve,
            95 | 96 | 99 => Self::Tormenta,
            _ => Self::SinLectura,
        }
    }
    pub fn nombre_es(&self) -> &'static str {
        match self {
            Self::Despejado => "Despejado",
            Self::Nublado => "Nublado",
            Self::Lluvia => "Lluvia",
            Self::Tormenta => "Tormenta",
            Self::Nieve => "Nieve",
            Self::Niebla => "Niebla",
            Self::SinLectura => "Sin lectura",
        }
    }
    pub fn nombre(&self, idioma: crate::i18n::Idioma) -> &'static str {
        use crate::i18n::Idioma::*;
        match (idioma, self) {
            (Es, _) => self.nombre_es(),
            (En, Self::Despejado) => "Clear",
            (En, Self::Nublado) => "Cloudy",
            (En, Self::Lluvia) => "Rain",
            (En, Self::Tormenta) => "Storm",
            (En, Self::Nieve) => "Snow",
            (En, Self::Niebla) => "Fog",
            (En, Self::SinLectura) => "No reading",
            (Zh, Self::Despejado) => "晴",
            (Zh, Self::Nublado) => "多云",
            (Zh, Self::Lluvia) => "雨",
            (Zh, Self::Tormenta) => "雷暴",
            (Zh, Self::Nieve) => "雪",
            (Zh, Self::Niebla) => "雾",
            (Zh, Self::SinLectura) => "无数据",
        }
    }
    /// Prop/símbolo que saca la mascota según el clima.
    pub fn adorno(&self) -> &'static str {
        match self {
            Self::Lluvia | Self::Tormenta => "☂",
            Self::Despejado => "🕶",
            Self::Nieve => "🧣",
            Self::Niebla => "🌫",
            Self::Nublado => "☁",
            Self::SinLectura => "",
        }
    }
    pub fn particula(&self) -> &'static str {
        match self {
            Self::Lluvia | Self::Tormenta => "💧",
            Self::Nieve => "❄",
            Self::Despejado => "☀",
            _ => "",
        }
    }
}

#[derive(Clone, Debug)]
pub struct LecturaClima {
    pub clima: Clima,
    pub temperatura: Option<f64>,
    pub viento_kmh: Option<f64>,
    pub es_dia: bool,
}

impl Default for LecturaClima {
    fn default() -> Self {
        Self { clima: Clima::SinLectura, temperatura: None, viento_kmh: None, es_dia: true }
    }
}

/// Consulta Open-Meteo (sin clave) para la ubicación que el usuario
/// escribió en ajustes. Sin ubicación configurada no se consulta nada.
pub fn consultar(latitud: f64, longitud: f64) -> Result<LecturaClima, String> {
    if !(-90.0..=90.0).contains(&latitud) || !(-180.0..=180.0).contains(&longitud) {
        return Err("Ubicación no válida: revisa latitud y longitud.".into());
    }
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={latitud}&longitude={longitud}&current=temperature_2m,weather_code,wind_speed_10m,is_day&timezone=auto"
    );
    let salida = std::process::Command::new("curl")
        .args(["-fsSL", "--max-time", "20", &url])
        .output()
        .map_err(|e| format!("No se pudo ejecutar curl: {e}"))?;
    if !salida.status.success() {
        return Err("Open-Meteo no respondió. Sin lectura.".into());
    }
    let v: serde_json::Value =
        serde_json::from_slice(&salida.stdout).map_err(|e| format!("Clima no entendido: {e}"))?;
    let actual = &v["current"];
    Ok(LecturaClima {
        clima: Clima::desde_codigo(actual["weather_code"].as_i64().unwrap_or(-1)),
        temperatura: actual["temperature_2m"].as_f64(),
        viento_kmh: actual["wind_speed_10m"].as_f64(),
        es_dia: actual["is_day"].as_i64().unwrap_or(1) == 1,
    })
}

/// Lugar encontrado por geocodificación a partir de la ciudad o el
/// código postal que escribió el usuario. Solo se guarda en local
/// tras que el usuario lo confirme en la lista de resultados.
#[derive(Clone, Debug, PartialEq)]
pub struct Ubicacion {
    pub nombre: String,
    pub region: String,
    pub pais: String,
    pub codigo_postal: String,
    pub latitud: f64,
    pub longitud: f64,
    pub zona_horaria: String,
}

impl Ubicacion {
    pub fn etiqueta(&self) -> String {
        let mut partes = vec![self.nombre.clone()];
        if !self.region.is_empty() && self.region != self.nombre { partes.push(self.region.clone()); }
        if !self.pais.is_empty() { partes.push(self.pais.clone()); }
        let mut texto = partes.join(", ");
        if !self.codigo_postal.is_empty() { texto.push_str(&format!(" · {}", self.codigo_postal)); }
        texto
    }
}

fn codificar_consulta(texto: &str) -> String {
    let mut salida = String::new();
    for b in texto.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => salida.push(b as char),
            b' ' => salida.push('+'),
            _ => salida.push_str(&format!("%{b:02X}")),
        }
    }
    salida
}

/// Interpreta la respuesta de Open-Meteo Geocoding. Separado de la red
/// para poder probarlo sin conexión.
pub fn interpretar_geocodificacion(v: &serde_json::Value, consulta: &str) -> Vec<Ubicacion> {
    let consulta = consulta.trim();
    let es_postal = !consulta.is_empty() && consulta.chars().all(|c| c.is_ascii_digit());
    let Some(resultados) = v["results"].as_array() else { return Vec::new() };
    resultados.iter().filter_map(|r| {
        let nombre = r["name"].as_str()?.to_string();
        let latitud = r["latitude"].as_f64()?;
        let longitud = r["longitude"].as_f64()?;
        let postales: Vec<String> = r["postcodes"].as_array()
            .map(|a| a.iter().filter_map(|p| p.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        let codigo_postal = if es_postal && postales.iter().any(|p| p == consulta) {
            consulta.to_string()
        } else { String::new() };
        Some(Ubicacion {
            nombre,
            region: r["admin1"].as_str().unwrap_or_default().to_string(),
            pais: r["country"].as_str().unwrap_or_default().to_string(),
            codigo_postal,
            latitud,
            longitud,
            zona_horaria: r["timezone"].as_str().unwrap_or_default().to_string(),
        })
    }).collect()
}

/// Busca ciudad o código postal con Open-Meteo Geocoding (gratuito,
/// sin clave). Nunca rastrea: solo busca lo que el usuario escribió.
pub fn buscar_ubicacion(consulta: &str, idioma: crate::i18n::Idioma) -> Result<Vec<Ubicacion>, String> {
    let consulta = consulta.trim();
    if consulta.chars().count() < 2 {
        return Err("Escribe tu ciudad o código postal.".into());
    }
    let lang = match idioma { crate::i18n::Idioma::Es => "es", crate::i18n::Idioma::En => "en", crate::i18n::Idioma::Zh => "zh" };
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=5&language={lang}&format=json",
        codificar_consulta(consulta)
    );
    let salida = std::process::Command::new("curl")
        .args(["-fsSL", "--max-time", "20", &url])
        .output()
        .map_err(|e| format!("No se pudo ejecutar curl: {e}"))?;
    if !salida.status.success() {
        return Err("Open-Meteo no respondió. Sin lectura.".into());
    }
    let v: serde_json::Value =
        serde_json::from_slice(&salida.stdout).map_err(|e| format!("Ubicación no entendida: {e}"))?;
    Ok(interpretar_geocodificacion(&v, consulta))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MomentoDia {
    Manana,
    Dia,
    Tarde,
    Noche,
}

impl MomentoDia {
    pub fn desde_hora(hora: u32) -> Self {
        match hora {
            6..=11 => Self::Manana,
            12..=18 => Self::Dia,
            19..=22 => Self::Tarde,
            _ => Self::Noche,
        }
    }
    pub fn adorno(&self) -> &'static str {
        match self {
            Self::Manana => "🥱",
            Self::Dia => "☀",
            Self::Tarde => "🌇",
            Self::Noche => "🌙",
        }
    }
}

/// Batería baja (<20 % y descargando) leída de /sys, sin espiar nada.
pub fn bateria_baja() -> bool {
    let Ok(entradas) = std::fs::read_dir("/sys/class/power_supply") else { return false };
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        let capacidad = std::fs::read_to_string(ruta.join("capacity"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok());
        let estado = std::fs::read_to_string(ruta.join("status")).unwrap_or_default();
        if let Some(c) = capacidad {
            if c < 20 && estado.trim() == "Discharging" {
                return true;
            }
        }
    }
    false
}

/// CPU caliente (>80 °C) desde zonas térmicas de /sys, si existen.
pub fn cpu_caliente() -> bool {
    let Ok(entradas) = std::fs::read_dir("/sys/class/thermal") else { return false };
    for entrada in entradas.flatten() {
        if let Ok(s) = std::fs::read_to_string(entrada.path().join("temp")) {
            if let Ok(mili) = s.trim().parse::<i64>() {
                if mili > 80_000 {
                    return true;
                }
            }
        }
    }
    false
}

/// Música sonando según playerctl (solo estado Playing, sin títulos).
pub fn musica_sonando() -> bool {
    std::process::Command::new("playerctl")
        .arg("status")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "Playing")
        .unwrap_or(false)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn codigos_wmo() {
        assert_eq!(Clima::desde_codigo(0), Clima::Despejado);
        assert_eq!(Clima::desde_codigo(63), Clima::Lluvia);
        assert_eq!(Clima::desde_codigo(73), Clima::Nieve);
        assert_eq!(Clima::desde_codigo(95), Clima::Tormenta);
        assert_eq!(Clima::desde_codigo(999), Clima::SinLectura);
        assert_eq!(Clima::Lluvia.adorno(), "☂");
    }

    #[test]
    fn geocodificacion_ciudad_y_codigo_postal() {
        let v: serde_json::Value = serde_json::json!({"results":[{
            "name":"Sevilla","latitude":37.38283,"longitude":-5.97317,
            "admin1":"Andalucía","country":"España","timezone":"Europe/Madrid",
            "postcodes":["41001","41002"]}]});
        let por_ciudad = interpretar_geocodificacion(&v, "Sevilla");
        assert_eq!(por_ciudad.len(), 1);
        assert_eq!(por_ciudad[0].etiqueta(), "Sevilla, Andalucía, España");
        let por_postal = interpretar_geocodificacion(&v, "41001");
        assert_eq!(por_postal[0].codigo_postal, "41001");
        assert!(por_postal[0].etiqueta().contains("41001"));
        assert!(interpretar_geocodificacion(&serde_json::json!({}), "Nada").is_empty());
        assert_eq!(codificar_consulta("San José"), "San+Jos%C3%A9");
    }

    #[test]
    fn momentos_del_dia() {
        assert_eq!(MomentoDia::desde_hora(8), MomentoDia::Manana);
        assert_eq!(MomentoDia::desde_hora(23), MomentoDia::Noche);
        assert_eq!(MomentoDia::desde_hora(3), MomentoDia::Noche);
    }
}
