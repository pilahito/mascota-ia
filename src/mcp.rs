//! Servidor MCP propio por stdio (JSON-RPC 2.0, un mensaje por línea).
//! Compatible con el saludo clásico `initialize` que usan Claude, agy
//! (Google Antigravity) y otros clientes MCP, y responde también a
//! `server/discover`. Solo escribe en stdout mensajes MCP; los avisos
//! van a stderr. No ejecuta nada: solo actualiza el estado local.

use crate::modelo::{agente_valido, ahora_unix, Estado, EstadoAgente, Uso};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;

pub const VERSION_PROTOCOLO: &str = "2025-06-18";

pub fn herramientas() -> Value {
    json!([
        {
            "name": "mascota_estado",
            "description": "Avisa a la mascota de escritorio del estado del agente: trabajando, esperando (necesita respuesta del usuario), error, reposo o terminado. Úsala al empezar una tarea larga, al pedir una decisión y al terminar.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "agente": {"type": "string", "enum": ["claude", "agy", "codex", "gemini", "cursor", "opencode", "otro"], "description": "Qué agente avisa. agy es Google Antigravity."},
                    "estado": {"type": "string", "enum": ["trabajando", "esperando", "error", "reposo", "terminado"]},
                    "mensaje": {"type": "string", "description": "Frase corta para la burbuja de la mascota, en español si el usuario habla español."},
                    "tarea": {"type": "string", "description": "Nombre corto de la tarea."}
                },
                "required": ["agente", "estado"]
            }
        },
        {
            "name": "mascota_uso",
            "description": "Registra el uso de tokens que el agente conoce de verdad (nunca inventado), con su fuente. La mascota lo muestra con fuente y hora.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "agente": {"type": "string", "enum": ["claude", "agy", "codex", "gemini", "cursor", "opencode", "otro"]},
                    "tokens_entrada": {"type": "integer", "minimum": 0},
                    "tokens_salida": {"type": "integer", "minimum": 0},
                    "tokens_total": {"type": "integer", "minimum": 0},
                    "fuente": {"type": "string", "description": "De dónde sale la cifra, p. ej. «Claude por MCP»."}
                },
                "required": ["agente"]
            }
        },
        {
            "name": "mascota_recordatorio",
            "description": "Crea un recordatorio local que la mascota mostrará dentro de unos minutos (descanso, revisión, etc.).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "texto": {"type": "string"},
                    "minutos": {"type": "integer", "minimum": 1, "maximum": 10080}
                },
                "required": ["texto", "minutos"]
            }
        },
        {
            "name": "mascota_leer",
            "description": "Lee el estado actual que muestra la mascota (agente, estado, mensaje, uso y recordatorios pendientes).",
            "inputSchema": {"type": "object", "properties": {}}
        }
    ])
}

fn respuesta(id: &Value, resultado: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": resultado})
}

fn error_rpc(id: &Value, codigo: i64, mensaje: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": codigo, "message": mensaje}})
}

fn texto_ok(texto: String) -> Value {
    json!({"content": [{"type": "text", "text": texto}], "isError": false})
}

fn texto_error(texto: String) -> Value {
    json!({"content": [{"type": "text", "text": texto}], "isError": true})
}

fn llamar_herramienta(nombre: &str, args: &Value, ruta: &Path) -> Value {
    let mut estado = Estado::cargar_de(ruta);
    match nombre {
        "mascota_estado" => {
            let agente = args.get("agente").and_then(Value::as_str).unwrap_or("");
            if !agente_valido(agente) {
                return texto_error(format!(
                    "Agente no válido: «{agente}». Usa claude, agy, codex, gemini, cursor, opencode u otro."
                ));
            }
            let estado_txt = args.get("estado").and_then(Value::as_str).unwrap_or("");
            let Some(nuevo) = EstadoAgente::desde_texto(estado_txt) else {
                return texto_error(format!(
                    "Estado no válido: «{estado_txt}». Usa trabajando, esperando, error, reposo o terminado."
                ));
            };
            let mensaje = args.get("mensaje").and_then(Value::as_str).unwrap_or("");
            let tarea = args.get("tarea").and_then(Value::as_str).unwrap_or("");
            estado.aplicar_aviso(agente, nuevo, mensaje, tarea);
            match estado.guardar_en(ruta) {
                Ok(()) => texto_ok(format!("Mascota avisada: {agente} está {}.", nuevo.clave())),
                Err(e) => texto_error(format!("No se pudo guardar el estado: {e}")),
            }
        }
        "mascota_uso" => {
            let agente = args.get("agente").and_then(Value::as_str).unwrap_or("");
            if !agente_valido(agente) {
                return texto_error(format!("Agente no válido: «{agente}»."));
            }
            let leer = |k: &str| args.get(k).and_then(Value::as_u64);
            let uso = Uso {
                tokens_entrada: leer("tokens_entrada"),
                tokens_salida: leer("tokens_salida"),
                tokens_total: leer("tokens_total"),
                fuente: args
                    .get("fuente")
                    .and_then(Value::as_str)
                    .unwrap_or("agente por MCP")
                    .chars()
                    .take(120)
                    .collect(),
                actualizado_unix: ahora_unix(),
            };
            if uso.total().is_none() {
                return texto_error(
                    "Sin cifras: pasa tokens_entrada, tokens_salida o tokens_total. No se inventa el uso."
                        .into(),
                );
            }
            estado.agente = agente.to_string();
            estado.uso = Some(uso);
            match estado.guardar_en(ruta) {
                Ok(()) => texto_ok("Uso registrado con fuente y hora.".into()),
                Err(e) => texto_error(format!("No se pudo guardar el uso: {e}")),
            }
        }
        "mascota_recordatorio" => {
            let texto = args.get("texto").and_then(Value::as_str).unwrap_or("").trim();
            let minutos = args.get("minutos").and_then(Value::as_u64).unwrap_or(0);
            if texto.is_empty() || minutos == 0 || minutos > 10_080 {
                return texto_error("Recordatorio no válido: texto y minutos (1–10080).".into());
            }
            let id = estado.anadir_recordatorio(texto, minutos);
            match estado.guardar_en(ruta) {
                Ok(()) => texto_ok(format!("Recordatorio {id} creado para dentro de {minutos} min.")),
                Err(e) => texto_error(format!("No se pudo guardar: {e}")),
            }
        }
        "mascota_leer" => {
            let resumen = json!({
                "agente": estado.agente,
                "estado": estado.estado.clave(),
                "mensaje": estado.mensaje,
                "tarea": estado.tarea,
                "actualizado_unix": estado.actualizado_unix,
                "fuente": estado.fuente,
                "uso": estado.uso.as_ref().map(|u| json!({
                    "tokens_entrada": u.tokens_entrada,
                    "tokens_salida": u.tokens_salida,
                    "tokens_total": u.total(),
                    "fuente": u.fuente,
                    "actualizado_unix": u.actualizado_unix
                })),
                "recordatorios_pendientes": estado.recordatorios.iter().filter(|r| !r.avisado).count()
            });
            texto_ok(resumen.to_string())
        }
        otro => texto_error(format!("Herramienta desconocida: {otro}")),
    }
}

/// Procesa un mensaje JSON-RPC. Devuelve None para notificaciones.
pub fn procesar(mensaje: &Value, ruta_estado: &Path) -> Option<Value> {
    let metodo = mensaje.get("method").and_then(Value::as_str).unwrap_or("");
    let id = mensaje.get("id").cloned();
    if id.is_none() {
        return None; // notificación (p. ej. notifications/initialized)
    }
    let id = id.unwrap();
    let params = mensaje.get("params").cloned().unwrap_or_else(|| json!({}));
    Some(match metodo {
        "initialize" => {
            let pedida = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(VERSION_PROTOCOLO);
            respuesta(
                &id,
                json!({
                    "protocolVersion": pedida,
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "mascota-ia", "version": env!("CARGO_PKG_VERSION")},
                    "instructions": "Avisa a la mascota con mascota_estado al trabajar, esperar respuesta, fallar o terminar. Registra tokens solo si los conoces de verdad con mascota_uso."
                }),
            )
        }
        "server/discover" => respuesta(
            &id,
            json!({
                "supportedVersions": [VERSION_PROTOCOLO],
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "mascota-ia", "version": env!("CARGO_PKG_VERSION")}
            }),
        ),
        "ping" => respuesta(&id, json!({})),
        "tools/list" => respuesta(&id, json!({"tools": herramientas()})),
        "tools/call" => {
            let nombre = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            respuesta(&id, llamar_herramienta(nombre, &args, ruta_estado))
        }
        otro => error_rpc(&id, -32601, &format!("Método no soportado: {otro}")),
    })
}

/// Bucle stdio: una línea JSON por mensaje, como pide MCP.
pub fn servir_stdio() -> std::io::Result<()> {
    let ruta = crate::modelo::ruta_estado();
    let entrada = std::io::stdin();
    let mut salida = std::io::stdout().lock();
    eprintln!("mascota-ia MCP listo (stdio). Estado en {}", ruta.display());
    for linea in entrada.lock().lines() {
        let linea = linea?;
        if linea.trim().is_empty() {
            continue;
        }
        let respuesta = match serde_json::from_str::<Value>(&linea) {
            Ok(mensaje) => procesar(&mensaje, &ruta),
            Err(e) => Some(error_rpc(&Value::Null, -32700, &format!("JSON no válido: {e}"))),
        };
        if let Some(r) = respuesta {
            writeln!(salida, "{r}")?;
            salida.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn ruta_prueba(nombre: &str) -> std::path::PathBuf {
        std::env::temp_dir()
            .join(format!("mascota-ia-mcp-{}-{nombre}", std::process::id()))
            .join("estado.json")
    }

    #[test]
    fn initialize_y_tools_list() {
        let ruta = ruta_prueba("init");
        let r = procesar(
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}),
            &ruta,
        )
        .unwrap();
        assert_eq!(r["result"]["serverInfo"]["name"], "mascota-ia");
        let r = procesar(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}), &ruta).unwrap();
        let nombres: Vec<&str> = r["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|h| h["name"].as_str())
            .collect();
        assert!(nombres.contains(&"mascota_estado"));
        assert!(nombres.contains(&"mascota_uso"));
        // La notificación no responde.
        assert!(procesar(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}), &ruta).is_none());
    }

    #[test]
    fn aviso_de_agy_y_lectura() {
        let ruta = ruta_prueba("agy");
        let r = procesar(
            &json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"mascota_estado","arguments":{"agente":"agy","estado":"esperando","mensaje":"¿Sigo?","tarea":"Prueba"}}}),
            &ruta,
        )
        .unwrap();
        assert_eq!(r["result"]["isError"], false);
        let estado = Estado::cargar_de(&ruta);
        assert_eq!(estado.agente, "agy");
        assert_eq!(estado.estado, EstadoAgente::Esperando);
        let r = procesar(
            &json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"mascota_leer","arguments":{}}}),
            &ruta,
        )
        .unwrap();
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("agy"));
        let _ = std::fs::remove_dir_all(ruta.parent().unwrap());
    }

    #[test]
    fn uso_sin_cifras_se_rechaza() {
        let ruta = ruta_prueba("uso");
        let r = procesar(
            &json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"mascota_uso","arguments":{"agente":"claude"}}}),
            &ruta,
        )
        .unwrap();
        assert_eq!(r["result"]["isError"], true);
        let r = procesar(
            &json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"mascota_uso","arguments":{"agente":"claude","tokens_entrada":10,"tokens_salida":5,"fuente":"prueba"}}}),
            &ruta,
        )
        .unwrap();
        assert_eq!(r["result"]["isError"], false);
        assert_eq!(Estado::cargar_de(&ruta).uso.unwrap().total(), Some(15));
        let _ = std::fs::remove_dir_all(ruta.parent().unwrap());
    }

    #[test]
    fn agente_invalido_se_rechaza() {
        let ruta = ruta_prueba("invalido");
        let r = procesar(
            &json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"mascota_estado","arguments":{"agente":"inventado","estado":"trabajando"}}}),
            &ruta,
        )
        .unwrap();
        assert_eq!(r["result"]["isError"], true);
    }
}
