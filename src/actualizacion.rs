//! Actualización desde la app, nunca silenciosa: comprueba la última
//! release de pilahito/mcpet en GitHub, avisa si hay versión nueva y
//! solo descarga tras confirmación expresa. La descarga se verifica
//! (tamaño y, si GitHub publica digest SHA-256, huella) y se extrae a
//! una carpeta aparte; ajustes y mascotas del usuario no se tocan.

use serde::Deserialize;
use std::path::PathBuf;

pub const REPO: &str = "pilahito/mcpet";

#[derive(Clone, Debug, Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub name: Option<String>,
    pub html_url: String,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
    pub digest: Option<String>,
}

impl Release {
    pub fn version(&self) -> String {
        self.tag_name.trim_start_matches('v').trim().to_string()
    }
    pub fn asset_zip(&self) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name.to_lowercase().ends_with(".zip"))
    }
    pub fn es_mas_nueva_que(&self, actual: &str) -> bool {
        comparar_versiones(&self.version(), actual) == std::cmp::Ordering::Greater
    }
}

/// Compara versiones tipo «0.5.0» o «0.4.0-mascotaia» por números.
pub fn comparar_versiones(a: &str, b: &str) -> std::cmp::Ordering {
    let numeros = |v: &str| -> Vec<u64> {
        v.split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .take(3)
            .map(|p| p.parse().unwrap_or(0))
            .collect()
    };
    let (na, nb) = (numeros(a), numeros(b));
    for i in 0..3 {
        match na.get(i).unwrap_or(&0).cmp(nb.get(i).unwrap_or(&0)) {
            std::cmp::Ordering::Equal => continue,
            otro => return otro,
        }
    }
    std::cmp::Ordering::Equal
}

pub fn carpeta_actualizaciones() -> PathBuf {
    let base = std::env::var("XDG_DATA_HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
                .join(".local/share")
        });
    base.join("mascota-ia/actualizaciones")
}

/// Consulta la API pública de GitHub con curl del sistema (sin claves).
pub fn comprobar() -> Result<Release, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let salida = std::process::Command::new("curl")
        .args(["-fsSL", "--max-time", "20", "-H", "Accept: application/vnd.github+json", &url])
        .output()
        .map_err(|e| format!("No se pudo ejecutar curl: {e}"))?;
    if !salida.status.success() {
        return Err("GitHub no respondió o no hay release publicada. Sin lectura.".into());
    }
    serde_json::from_slice(&salida.stdout)
        .map_err(|e| format!("Respuesta de GitHub no entendida: {e}"))
}

/// Descarga y extrae el zip de la release tras confirmación del usuario.
/// Devuelve la carpeta extraída. No borra ajustes ni mascotas: todo va
/// a ~/.local/share/mascota-ia/actualizaciones/<versión>/.
pub fn descargar_y_extraer(release: &Release) -> Result<PathBuf, String> {
    let asset = release
        .asset_zip()
        .ok_or_else(|| "La release no trae zip descargable. Sin lectura.".to_string())?;
    let carpeta = carpeta_actualizaciones().join(release.version());
    std::fs::create_dir_all(&carpeta).map_err(|e| e.to_string())?;
    let zip = carpeta.join(&asset.name);
    let estado = std::process::Command::new("curl")
        .args(["-fSL", "--max-time", "300", "-o"])
        .arg(&zip)
        .arg(&asset.browser_download_url)
        .status()
        .map_err(|e| format!("No se pudo ejecutar curl: {e}"))?;
    if !estado.success() {
        return Err("La descarga falló; no se ha aplicado nada.".into());
    }
    let tamano = std::fs::metadata(&zip).map(|m| m.len()).unwrap_or(0);
    if asset.size > 0 && tamano != asset.size {
        return Err(format!(
            "Tamaño no coincide ({tamano} de {} bytes); no se aplica.",
            asset.size
        ));
    }
    if let Some(digest) = &asset.digest {
        if let Some(esperado) = digest.strip_prefix("sha256:") {
            let salida = std::process::Command::new("sha256sum")
                .arg(&zip)
                .output()
                .map_err(|e| format!("No se pudo verificar SHA-256: {e}"))?;
            let texto = String::from_utf8_lossy(&salida.stdout);
            let obtenido = texto.split_whitespace().next().unwrap_or("");
            if !obtenido.eq_ignore_ascii_case(esperado) {
                return Err("La huella SHA-256 no coincide; no se aplica.".into());
            }
        }
    }
    // Extracción con unzip si está; si no, python3 -m zipfile.
    let extraido = carpeta.join("extraido");
    std::fs::create_dir_all(&extraido).map_err(|e| e.to_string())?;
    let ok = std::process::Command::new("unzip")
        .args(["-o", "-q"])
        .arg(&zip)
        .arg("-d")
        .arg(&extraido)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
        || std::process::Command::new("python3")
            .args(["-m", "zipfile", "-e"])
            .arg(&zip)
            .arg(&extraido)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
    if !ok {
        return Err("El zip no se pudo extraer; no se ha aplicado nada.".into());
    }
    Ok(extraido)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::cmp::Ordering;

    #[test]
    fn compara_versiones() {
        assert_eq!(comparar_versiones("0.6.0", "0.5.0"), Ordering::Greater);
        assert_eq!(comparar_versiones("0.4.0-mascotaia", "0.5.0"), Ordering::Less);
        assert_eq!(comparar_versiones("v0.5.0", "0.5.0"), Ordering::Equal);
    }

    #[test]
    fn release_desde_json() {
        let r: Release = serde_json::from_str(
            r#"{"tag_name":"v0.6.0","name":"MascotaIA","html_url":"https://github.com/pilahito/mcpet/releases/tag/v0.6.0","assets":[{"name":"MascotaIA.zip","browser_download_url":"https://example.invalid/MascotaIA.zip","size":123,"digest":"sha256:abc"}]}"#,
        )
        .unwrap();
        assert!(r.es_mas_nueva_que("0.5.0"));
        assert_eq!(r.asset_zip().unwrap().name, "MascotaIA.zip");
    }
}
