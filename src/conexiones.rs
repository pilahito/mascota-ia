//! Detección honesta de conexiones con agentes ya instalados en el PC.
//!
//! MascotaIA nunca pide contraseñas ni lee tokens. Solo mira señales
//! locales que no revelan secretos: si el binario existe en PATH, si hay
//! carpetas/ficheros de configuración conocidos y si la configuración MCP
//! menciona a MascotaIA. Que exista una señal no garantiza que la sesión
//! siga válida: por eso la interfaz dice «detectado» o «Sin lectura».

use crate::i18n::Idioma;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conexion {
    pub clave: &'static str,
    pub nombre: &'static str,
    pub instalado: bool,
    pub sesion_local: bool,
    pub mcp_configurado: bool,
    pub detalle: String,
    pub comando_inicio: &'static str,
    pub comando_mcp: &'static str,
}

impl Conexion {
    pub fn estado(&self, idioma: Idioma) -> &'static str {
        match idioma {
            Idioma::Es => self.estado_es(),
            Idioma::En => {
                if self.mcp_configurado && self.sesion_local { "Connected (MCP and local session detected)" }
                else if self.mcp_configurado { "MCP configured; session: no reading" }
                else if self.sesion_local { "Local session detected; MCP not connected yet" }
                else if self.instalado { "Installed; session: no reading" }
                else { "Not detected" }
            }
            Idioma::Zh => {
                if self.mcp_configurado && self.sesion_local { "已连接（检测到 MCP 与本地会话）" }
                else if self.mcp_configurado { "MCP 已配置；会话无数据" }
                else if self.sesion_local { "检测到本地会话；尚未连接 MCP" }
                else if self.instalado { "已安装；会话无数据" }
                else { "未检测到" }
            }
        }
    }
    pub fn detalle_idioma(&self, idioma: Idioma) -> &'static str {
        match (idioma, self.clave) {
            (Idioma::En, "agy") => "Sign in with your Google account inside agy and use your plan quota. MascotaIA never sees your password or token.",
            (Idioma::Zh, "agy") => "在 agy 内用 Google 账号登录并使用套餐配额。MascotaIA 不会看到你的密码或令牌。",
            (Idioma::En, "gemini") => "For personal accounts, Google moved free/Pro/Ultra sign-in to agy on 2026-06-18. Gemini CLI continues with an API key, Vertex or a Code Assist licence.",
            (Idioma::Zh, "gemini") => "个人账号的免费/Pro/Ultra 登录已于 2026-06-18 迁移到 agy。Gemini CLI 继续支持 API 密钥、Vertex 或 Code Assist 许可。",
            (Idioma::En, "claude") => "Sign in inside Claude; MascotaIA only connects over MCP and never reads your credentials.",
            (Idioma::Zh, "claude") => "在 Claude 内登录；MascotaIA 仅通过 MCP 连接，绝不读取你的凭据。",
            (Idioma::En, "codex") => "Sign in inside Codex; MascotaIA connects over MCP.",
            (Idioma::Zh, "codex") => "在 Codex 内登录；MascotaIA 通过 MCP 连接。",
            (Idioma::En, _) => "Any stdio MCP client can report to the pet.",
            (Idioma::Zh, _) => "任何 stdio MCP 客户端都可以通知宠物。",
            (Idioma::Es, "agy") => "Inicia sesión con tu cuenta Google dentro de agy y usa la cuota de tu plan. MascotaIA no ve tu contraseña ni tu token.",
            (Idioma::Es, "gemini") => "Con cuenta personal, Google movió el inicio gratuito/Pro/Ultra a agy el 18-06-2026. Gemini CLI sigue con clave API, Vertex o licencia Code Assist.",
            (Idioma::Es, "claude") => "Inicia sesión dentro de Claude; MascotaIA solo se conecta por MCP y no lee tus credenciales.",
            (Idioma::Es, "codex") => "Inicia sesión dentro de Codex; MascotaIA se conecta por MCP.",
            (Idioma::Es, _) => "Cualquier cliente MCP por stdio puede avisar a la mascota.",
        }
    }
    pub fn estado_es(&self) -> &'static str {
        if self.mcp_configurado && self.sesion_local {
            "Conectado (MCP y sesión local detectados)"
        } else if self.mcp_configurado {
            "MCP configurado; sesión Sin lectura"
        } else if self.sesion_local {
            "Sesión local detectada; falta conectar MCP"
        } else if self.instalado {
            "Instalado; sesión Sin lectura"
        } else {
            "No detectado"
        }
    }
}

pub fn casa() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

pub fn directorio_config() -> PathBuf {
    if let Ok(p) = std::env::var("MASCOTA_IA_CONFIG") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
        if !x.trim().is_empty() {
            return PathBuf::from(x).join("mascota-ia");
        }
    }
    casa().join(".config/mascota-ia")
}

pub fn ruta_clave_gemini() -> PathBuf {
    directorio_config().join("gemini-api-key.env")
}

fn binario_en_path(nombre: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else { return false };
    std::env::split_paths(&path).any(|dir| {
        let candidato = dir.join(nombre);
        candidato.is_file()
    })
}

fn existe_alguno(rutas: &[PathBuf]) -> bool {
    rutas.iter().any(|r| r.exists())
}

fn mcp_menciona_mascota(rutas: &[PathBuf]) -> bool {
    rutas.iter().any(|r| {
        std::fs::read_to_string(r)
            .map(|t| t.contains("mascota-ia"))
            .unwrap_or(false)
    })
}

pub fn detectar() -> Vec<Conexion> {
    let mut conexiones = detectar_en(&casa());
    if clave_gemini_guardada() || env_clave_gemini() {
        if let Some(g) = conexiones.iter_mut().find(|c| c.clave == "gemini") {
            g.sesion_local = true;
        }
    }
    conexiones
}

/// Versión comprobable con una casa de prueba. No lee contenidos de
/// credenciales: de los ficheros de sesión solo mira si existen.
pub fn detectar_en(casa: &Path) -> Vec<Conexion> {
    let gemini = casa.join(".gemini");
    let agy_mcp = vec![
        gemini.join("config/mcp_config.json"),
        gemini.join("antigravity-cli/mcp_config.json"),
    ];
    let gemini_mcp = vec![gemini.join("settings.json")];
    let claude_mcp = vec![
        casa.join(".claude.json"),
        casa.join(".claude/settings.json"),
        casa.join(".config/claude/settings.json"),
    ];
    vec![
        Conexion {
            clave: "agy",
            nombre: "agy (Google Antigravity)",
            instalado: binario_en_path("agy"),
            // La sesión OAuth de agy vive en el llavero del sistema, que
            // MascotaIA no abre. Estas carpetas solo indican uso previo.
            sesion_local: existe_alguno(&[
                gemini.join("antigravity-cli/settings.json"),
                gemini.join("config/mcp_config.json"),
                casa.join(".antigravitycli"),
            ]),
            mcp_configurado: mcp_menciona_mascota(&agy_mcp),
            detalle: "Inicia sesión con tu cuenta Google dentro de agy y usa la cuota de tu plan. MascotaIA no ve tu contraseña ni tu token.".into(),
            comando_inicio: "agy",
            comando_mcp: "agy mcp add mascota-ia mascota-ia mcp",
        },
        Conexion {
            clave: "gemini",
            nombre: "Google / Gemini CLI",
            instalado: binario_en_path("gemini"),
            sesion_local: existe_alguno(&[
                gemini.join("oauth_creds.json"),
                gemini.join("google_accounts.json"),
            ]),
            mcp_configurado: mcp_menciona_mascota(&gemini_mcp),
            detalle: "Con cuenta personal, Google movió el inicio gratuito/Pro/Ultra a agy el 18-06-2026. Gemini CLI sigue con clave API, Vertex o licencia Code Assist.".into(),
            comando_inicio: "gemini",
            comando_mcp: "Añade mascota-ia a ~/.gemini/settings.json (ver guía)",
        },
        Conexion {
            clave: "claude",
            nombre: "Claude",
            instalado: binario_en_path("claude"),
            sesion_local: existe_alguno(&[
                casa.join(".claude.json"),
                casa.join(".claude/settings.json"),
                casa.join(".config/claude"),
            ]),
            mcp_configurado: mcp_menciona_mascota(&claude_mcp),
            detalle: "Inicia sesión dentro de Claude; MascotaIA solo se conecta por MCP y no lee tus credenciales.".into(),
            comando_inicio: "claude",
            comando_mcp: "claude mcp add mascota-ia -- mascota-ia mcp",
        },
        Conexion {
            clave: "codex",
            nombre: "Codex",
            instalado: binario_en_path("codex"),
            sesion_local: existe_alguno(&[casa.join(".codex/auth.json"), casa.join(".codex/config.toml")]),
            mcp_configurado: mcp_menciona_mascota(&[casa.join(".codex/config.toml")]),
            detalle: "Inicia sesión dentro de Codex; MascotaIA se conecta por MCP.".into(),
            comando_inicio: "codex",
            comando_mcp: "codex mcp add mascota-ia -- mascota-ia mcp",
        },
        Conexion {
            clave: "opencode",
            nombre: "OpenCode / otro MCP",
            instalado: binario_en_path("opencode"),
            sesion_local: existe_alguno(&[
                casa.join(".config/opencode/opencode.json"),
                casa.join(".local/share/opencode/auth.json"),
            ]),
            mcp_configurado: mcp_menciona_mascota(&[casa.join(".config/opencode/opencode.json")]),
            detalle: "Cualquier cliente MCP por stdio puede avisar a la mascota.".into(),
            comando_inicio: "opencode",
            comando_mcp: "Comando mascota-ia, argumento mcp",
        },
    ]
}

pub fn env_clave_gemini() -> bool {
    ["GEMINI_API_KEY", "GOOGLE_API_KEY"].iter().any(|k| {
        std::env::var(k).map(|v| !v.trim().is_empty()).unwrap_or(false)
    })
}

pub fn clave_gemini_guardada() -> bool {
    std::fs::metadata(ruta_clave_gemini())
        .map(|m| m.is_file() && m.len() > 0)
        .unwrap_or(false)
}

/// Guarda la clave creada por el usuario en Google AI Studio solo en su
/// PC, con permisos 600. Nunca se muestra ni se sube a ningún sitio.
pub fn guardar_clave_gemini(clave: &str) -> std::io::Result<PathBuf> {
    guardar_clave_gemini_en(clave, &ruta_clave_gemini())
}

pub fn guardar_clave_gemini_en(clave: &str, ruta: &Path) -> std::io::Result<PathBuf> {
    let clave = clave.trim();
    if clave.is_empty() || clave.chars().any(|c| c.is_whitespace()) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "La clave está vacía o lleva espacios; pégala tal cual la copiaste de AI Studio.",
        ));
    }
    if let Some(dir) = ruta.parent() {
        std::fs::create_dir_all(dir)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
        }
    }
    std::fs::write(ruta, format!("GEMINI_API_KEY={clave}\n"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(ruta.to_path_buf())
}

pub fn borrar_clave_gemini() -> std::io::Result<()> {
    match std::fs::remove_file(ruta_clave_gemini()) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn casa_prueba(nombre: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mascota-ia-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn sin_senales_todo_sin_lectura() {
        let casa = casa_prueba("sin-senales");
        let conexiones = detectar_en(&casa);
        assert!(conexiones.iter().all(|c| !c.sesion_local && !c.mcp_configurado));
        assert!(conexiones.iter().any(|c| c.estado_es().contains("Sin lectura")
            || c.estado_es() == "No detectado"));
        let _ = std::fs::remove_dir_all(casa);
    }

    #[test]
    fn detecta_mcp_de_agy_y_claude_sin_leer_secretos() {
        let casa = casa_prueba("con-mcp");
        std::fs::create_dir_all(casa.join(".gemini/config")).unwrap();
        std::fs::write(
            casa.join(".gemini/config/mcp_config.json"),
            r#"{"mcpServers":{"mascota-ia":{"command":"mascota-ia","args":["mcp"]}}}"#,
        )
        .unwrap();
        std::fs::write(casa.join(".claude.json"), r#"{"mcpServers":{"mascota-ia":{}}}"#).unwrap();
        let conexiones = detectar_en(&casa);
        let agy = conexiones.iter().find(|c| c.clave == "agy").unwrap();
        let claude = conexiones.iter().find(|c| c.clave == "claude").unwrap();
        assert!(agy.mcp_configurado && agy.sesion_local);
        assert!(claude.mcp_configurado && claude.sesion_local);
        assert!(agy.estado_es().starts_with("Conectado"));
        let _ = std::fs::remove_dir_all(casa);
    }

    #[test]
    fn guardar_clave_local_con_permisos_600() {
        let casa = casa_prueba("clave");
        let ruta = casa.join(".config/mascota-ia/gemini-api-key.env");
        guardar_clave_gemini_en("clave-de-prueba-sin-espacios", &ruta).unwrap();
        assert!(ruta.exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = std::fs::metadata(&ruta).unwrap().permissions().mode() & 0o777;
            assert_eq!(modo, 0o600);
        }
        assert!(guardar_clave_gemini_en("con espacios", &ruta).is_err());
        assert!(guardar_clave_gemini_en("   ", &ruta).is_err());
        let _ = std::fs::remove_dir_all(casa);
    }
}
