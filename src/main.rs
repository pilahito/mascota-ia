//! MascotaIA: mascota de escritorio en Rust para Linux/TitanOS.
//! Al abrir solo se ve la mascota suelta flotando por la pantalla,
//! sin pestaña ni panel; el panel aparece con clic derecho o el
//! botón ▢ y al cerrarlo queda solo ella (0.6.0).
//! Modos: (sin argumentos) mascota suelta · `mcp` servidor MCP stdio ·
//! `avisar <agente> <estado> [mensaje]` · `doctor` comprobación honesta ·
//! `interactuar` alterna el click-through (atajo de Hyprland).

use mascota_ia::conexiones;
use mascota_ia::modelo::{self, Estado, EstadoAgente};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("mcp") => {
            if let Err(e) = mascota_ia::mcp::servir_stdio() {
                eprintln!("MCP terminó con error: {e}");
                std::process::exit(1);
            }
        }
        Some("avisar") => avisar(&args[1..]),
        Some("doctor") => doctor(),
        Some("conexiones") => conexiones_cli(),
        Some("interactuar") => interactuar_cli(),
        Some("accion") => accion_cli(&args[1..]),
        Some("--help") | Some("-h") | Some("ayuda") => ayuda(),
        Some(otro) => {
            eprintln!("Modo desconocido: {otro}\n");
            ayuda();
            std::process::exit(2);
        }
        None => ventana(),
    }
}

fn ayuda() {
    println!(
        "MascotaIA {}\n\nUso:\n  mascota-ia                 Abre la mascota de escritorio\n  mascota-ia mcp             Servidor MCP por stdio (Claude, agy, otros)\n  mascota-ia avisar <agente> <estado> [mensaje]\n                             agentes: claude agy codex gemini cursor opencode otro\n                             estados: trabajando esperando error reposo terminado\n  mascota-ia doctor          Comprueba estado, rutas y agentes conocidos\n  mascota-ia conexiones      Detecta sesiones locales y MCP sin leer secretos\n  mascota-ia interactuar     Alterna click-through (para atajo de Hyprland, p. ej. SUPER+F8)\n  mascota-ia accion <clave>  Ejecuta una acción de menú en la mascota abierta (hablar, juegos, conexiones…)",
        env!("CARGO_PKG_VERSION")
    );
}

fn avisar(args: &[String]) {
    let (Some(agente), Some(estado_txt)) = (args.first(), args.get(1)) else {
        eprintln!("Uso: mascota-ia avisar <agente> <estado> [mensaje]");
        std::process::exit(2);
    };
    if !modelo::agente_valido(agente) {
        eprintln!("Agente no válido: {agente}");
        std::process::exit(2);
    }
    let Some(estado) = EstadoAgente::desde_texto(estado_txt) else {
        eprintln!("Estado no válido: {estado_txt}");
        std::process::exit(2);
    };
    let mensaje = args[2..].join(" ");
    let mut e = Estado::cargar();
    e.aplicar_aviso(agente, estado, &mensaje, "");
    e.fuente = "manual".into();
    match e.guardar() {
        Ok(()) => println!("Mascota avisada: {agente} está {}.", estado.clave()),
        Err(err) => {
            eprintln!("No se pudo guardar: {err}");
            std::process::exit(1);
        }
    }
}

fn doctor() {
    let ruta = modelo::ruta_estado();
    let e = Estado::cargar();
    println!("MascotaIA {} — doctor", env!("CARGO_PKG_VERSION"));
    println!("Fichero de estado: {}", ruta.display());
    println!(
        "Estado actual: {} / {} ({})",
        modelo::nombre_agente(&e.agente),
        e.estado.clave(),
        modelo::hace_cuanto(e.actualizado_unix, modelo::ahora_unix())
    );
    match &e.uso {
        Some(u) => println!(
            "Uso: {} tokens · fuente: {} · {}",
            u.total().map(|n| n.to_string()).unwrap_or_else(|| "Sin lectura".into()),
            u.fuente,
            modelo::formatear_hora(u.actualizado_unix)
        ),
        None => println!("Uso: Sin lectura (ningún agente ha registrado tokens)."),
    }
    println!("Recordatorios pendientes: {}", e.recordatorios.iter().filter(|r| !r.avisado).count());
    println!("Agentes conocidos: claude, agy (Google Antigravity), codex, gemini, cursor, opencode, otro.");
    println!("Sesión: XDG_SESSION_TYPE={} WAYLAND_DISPLAY={}",
        std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "Sin lectura".into()),
        std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "Sin lectura".into()));
    for c in conexiones::detectar() {
        println!("Conexión {}: {}", c.nombre, c.estado_es());
    }
    println!("Clave API de Gemini guardada en MascotaIA: {}", if conexiones::clave_gemini_guardada() { "sí, solo en este PC (no se muestra)" } else { "Sin lectura" });
    println!("Mascota suelta sin pestaña, siempre visible, transparencia, paseo por la pantalla y click-through: Sin verificar hasta probarla en TitanOS/Hyprland (reglas en el README).");
}

fn accion_cli(args: &[String]) {
    let Some(clave) = args.first() else {
        eprintln!("Uso: mascota-ia accion <hablar|juegos|tetris|pong|emociones|mascotas|conexiones|clima|ajustes|panel|pomodoro|recordatorios|actualizar|click-through|paseo|tema|cerrar>");
        std::process::exit(2);
    };
    match mascota_ia::menus::Accion::desde_clave(clave) {
        Some(accion) => match mascota_ia::menus::pedir_accion(accion) {
            Ok(()) => println!("Acción pedida a la mascota: {}", accion.clave()),
            Err(e) => { eprintln!("No se pudo pedir: {e}"); std::process::exit(1); }
        },
        None => { eprintln!("Acción no válida: {clave}"); std::process::exit(2); }
    }
}

fn interactuar_cli() {
    match mascota_ia::ventana::alternar_interactuar() {
        Ok(true) => println!("MascotaIA: ya puedes tocar la mascota (click-through desactivado)."),
        Ok(false) => println!("MascotaIA: click-through activado; la mascota no estorba. Repite el atajo para tocarla."),
        Err(e) => { eprintln!("No se pudo alternar: {e}"); std::process::exit(1); }
    }
}

fn conexiones_cli() {
    println!("MascotaIA {} — conexiones", env!("CARGO_PKG_VERSION"));
    println!("Inicia sesión dentro de cada agente; MascotaIA nunca pide contraseñas ni lee tokens.");
    println!("Google en agy usa la cuota de tu cuenta/plan y no da una clave API; la clave de Gemini se crea en Google AI Studio.");
    for c in conexiones::detectar() {
        println!("\n{}: {}", c.nombre, c.estado_es());
        println!("  {}", c.detalle);
        println!("  Iniciar sesión: {}", c.comando_inicio);
        println!("  Conectar MCP: {}", c.comando_mcp);
    }
    println!("\nClave API de Gemini: {}", if conexiones::clave_gemini_guardada() { "guardada solo en este PC (permisos 600, no se muestra)" } else { "Sin lectura" });
}

#[cfg(not(feature = "gui"))]
fn ventana() {
    eprintln!("Esta compilación no lleva ventana (sin la característica gui). Usa `mascota-ia mcp` o compila con cargo build --release.");
    std::process::exit(2);
}

#[cfg(feature = "gui")]
fn ventana() {
    use eframe::egui;
    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("MascotaIA")
            // Al abrir, solo la mascota suelta y su burbuja pequeña:
            // nada de pestaña ni panel visible.
            .with_inner_size(mascota_ia::ventana::tamano_ventana(false, 240.0))
            .with_min_inner_size([280.0, 320.0])
            .with_transparent(true)
            .with_decorations(false)
            .with_always_on_top()
            .with_mouse_passthrough(false)
            .with_resizable(true),
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "MascotaIA",
        opciones,
        Box::new(|cc| Ok(Box::new(gui::App::nueva(cc)))),
    ) {
        eprintln!("No se pudo abrir la ventana: {e}");
        std::process::exit(1);
    }
}

#[cfg(feature = "gui")]
mod gui {
    use eframe::egui::{self, Color32, RichText, Rounding, Stroke};
    use mascota_ia::i18n::{t, Idioma};
    use mascota_ia::actualizacion;
    use mascota_ia::clima::{self, LecturaClima, MomentoDia, Ubicacion};
    use mascota_ia::emociones::{self, Emocion};
    use mascota_ia::juegos::{Pong, Tetris, TETRIS_ALTO, TETRIS_ANCHO};
    use mascota_ia::mascotas::{self, arte, Expresion, Mascota};
    use mascota_ia::conexiones::{self, Conexion};
    use mascota_ia::modelo::{self, Estado};
    use mascota_ia::chibi;
    use mascota_ia::menus::{self, Accion};
    use mascota_ia::ventana;
    use serde::{Deserialize, Serialize};
    use std::path::PathBuf;
    use std::time::SystemTime;

    #[derive(Serialize, Deserialize)]
    struct Ajustes {
        mascota: String,
        idioma: String,
        #[serde(default)]
        panel_abierto: bool,
        #[serde(default)]
        click_through: bool,
        #[serde(default = "tamano_defecto")]
        tamano: f32,
        #[serde(default = "verdadero")]
        simbolos: bool,
        #[serde(default = "verdadero")]
        frases: bool,
        #[serde(default)]
        sonidos: bool,
        #[serde(default = "verdadero")]
        vida: bool,
        #[serde(default = "verdadero")]
        paseo: bool,
        #[serde(default)]
        rendimiento: bool,
        #[serde(default)]
        varias_mascotas: bool,
        #[serde(default = "verdadero")]
        temporada: bool,
        #[serde(default)]
        mejor_tetris: u64,
        #[serde(default)]
        victorias_pong: u64,
        #[serde(default)]
        clima_activo: bool,
        #[serde(default)]
        ciudad: String,
        #[serde(default)]
        region: String,
        #[serde(default)]
        pais: String,
        #[serde(default)]
        codigo_postal: String,
        #[serde(default)]
        zona_horaria: String,
        #[serde(default)]
        latitud: String,
        #[serde(default)]
        longitud: String,
        #[serde(default)]
        cumpleanos: String,
        #[serde(default)]
        cuenta_atras: String,
        #[serde(default = "verdadero")]
        menus_avanzados: bool,
        #[serde(default = "verdadero")]
        menu_radial: bool,
        #[serde(default = "verdadero")]
        acciones_burbuja: bool,
        #[serde(default)]
        menu_bandeja: bool,
        #[serde(default = "tema_defecto")]
        tema: String,
        #[serde(default = "verdadero")]
        botones_chibi: bool,
    }
    fn tema_defecto() -> String { "tema_oscuro".into() }
    fn verdadero() -> bool { true }
    fn tamano_defecto() -> f32 {
        240.0
    }
    impl Default for Ajustes {
        fn default() -> Self {
            Self { mascota: "sirvienta-azul".into(), idioma: Idioma::del_sistema().clave().into(), panel_abierto: false, click_through: false, tamano: tamano_defecto(), simbolos: true, frases: true, sonidos: false, vida: true, paseo: true, rendimiento: false, varias_mascotas: false, temporada: true, mejor_tetris: 0, victorias_pong: 0, clima_activo: false, ciudad: String::new(), region: String::new(), pais: String::new(), codigo_postal: String::new(), zona_horaria: String::new(), latitud: String::new(), longitud: String::new(), cumpleanos: String::new(), cuenta_atras: String::new(), menus_avanzados: true, menu_radial: true, acciones_burbuja: true, menu_bandeja: false, tema: tema_defecto(), botones_chibi: true }
        }
    }
    fn ruta_ajustes() -> PathBuf {
        let base = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".config")
            });
        base.join("mascota-ia/ajustes.json")
    }


    fn color_chibi(c: [u8; 3]) -> Color32 { Color32::from_rgb(c[0], c[1], c[2]) }

    /// Textura de un sticker kawaii, decodificada una sola vez por clave.
    fn textura_icono_kawaii(ctx: &egui::Context, clave: &str) -> Option<egui::TextureHandle> {
        use std::collections::HashMap;
        use std::sync::{Mutex, OnceLock};
        static CACHE: OnceLock<Mutex<HashMap<String, egui::TextureHandle>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(t) = cache.lock().ok()?.get(clave) { return Some(t.clone()); }
        let png = chibi::icono_png(clave)?;
        let img = image::load_from_memory(png).ok()?.to_rgba8();
        let color = egui::ColorImage::from_rgba_unmultiplied(
            [img.width() as usize, img.height() as usize], img.as_raw());
        let textura = ctx.load_texture(format!("kawaii-{clave}"), color, egui::TextureOptions::LINEAR);
        cache.lock().ok()?.insert(clave.to_string(), textura.clone());
        Some(textura)
    }

    /// Dibuja un sticker flotante con sombra suave y escala elástica.
    fn dibujar_sticker_kawaii(pintor: &egui::Painter, ctx: &egui::Context,
                              clave: &str, centro: egui::Pos2, lado: f32) {
        if let Some(textura) = textura_icono_kawaii(ctx, clave) {
            let destino = egui::Rect::from_center_size(centro, egui::vec2(lado, lado));
            pintor.image(textura.id(), destino.translate(egui::vec2(0.0, lado * 0.055)),
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::from_rgba_unmultiplied(25, 12, 45, 72));
            pintor.image(textura.id(), destino,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE);
        }
    }


    /// Botón sticker kawaii: ilustración detallada, pastilla, brillo y
    /// rebote suave al pasar/tocar. Si `chibi_activo` es false,
    /// botón normal de siempre.
    fn boton_chibi(ui: &mut egui::Ui, texto: &str, clave: &str, activo: bool,
                   chibi_activo: bool, tiempo: f64) -> egui::Response {
        if !chibi_activo {
            return if activo {
                ui.selectable_label(true, texto)
            } else {
                ui.button(texto)
            };
        }
        let estilo = chibi::estilo_para(clave);
        let fuente = egui::FontId::proportional(13.5);
        let ancho_texto = ui.painter()
            .layout_no_wrap(texto.to_owned(), fuente.clone(), color_chibi(estilo.texto))
            .size().x;
        let ancho = (ancho_texto + 78.0).min(ui.available_width().max(72.0));
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(ancho, 50.0), egui::Sense::click());
        let encima = resp.hovered();
        let pulsado = resp.is_pointer_button_down_on();
        if encima {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            ui.ctx().request_repaint();
        }
        let escala = chibi::rebote(tiempo, encima, pulsado);
        let centro = rect.center() + egui::vec2(0.0, chibi::salto(tiempo, encima, pulsado));
        let dibujo = egui::Rect::from_center_size(
            centro, egui::vec2(rect.width() * escala, rect.height() * escala));
        let pintor = ui.painter();
        let radio = chibi::radio(dibujo.height());
        // Sombra suave de gomita.
        pintor.rect_filled(dibujo.translate(egui::vec2(0.0, 3.0)),
            Rounding::same(radio), Color32::from_rgba_unmultiplied(30, 20, 50, 70));
        let fondo = if encima || activo {
            chibi::aclarar(estilo.pastel, 0.28)
        } else {
            estilo.pastel
        };
        pintor.rect_filled(dibujo, Rounding::same(radio), color_chibi(fondo));
        pintor.rect_stroke(dibujo, Rounding::same(radio),
            Stroke::new(if activo { 3.0_f32 } else { 2.0_f32 }, color_chibi(estilo.borde)));
        pintor.rect_stroke(dibujo.shrink(2.5), Rounding::same((radio - 2.5).max(6.0)),
            Stroke::new(1.4_f32, Color32::WHITE));
        // Brillo superior.
        let brillo = egui::Rect::from_min_size(
            dibujo.min + egui::vec2(14.0, 4.0),
            egui::vec2((dibujo.width() * 0.42).max(18.0), 7.0));
        pintor.rect_filled(brillo, Rounding::same(4.0),
            Color32::from_rgba_unmultiplied(255, 255, 255, chibi::brillo(encima, pulsado)));
        // Sticker kawaii ilustrado a la izquierda y etiqueta en pastilla.
        dibujar_sticker_kawaii(pintor, ui.ctx(), clave,
            egui::pos2(dibujo.left() + 27.0, dibujo.center().y - 2.0), 52.0 * escala);
        pintor.text(egui::pos2(dibujo.left() + 56.0, dibujo.center().y),
            egui::Align2::LEFT_CENTER, texto, fuente, color_chibi(estilo.texto));
        if activo {
            pintor.text(egui::pos2(dibujo.right() - 12.0, dibujo.center().y),
                egui::Align2::CENTER_CENTER, "♥",
                egui::FontId::proportional(13.0), color_chibi(estilo.borde));
        }
        resp
    }

    /// Botón sticker kawaii para ✕ / ▢ de la burbuja y el panel.
    fn boton_redondo_chibi(ui: &mut egui::Ui, simbolo: &str, clave: &str,
                           chibi_activo: bool, tiempo: f64) -> egui::Response {
        if !chibi_activo {
            return ui.button(simbolo);
        }
        let estilo = chibi::estilo_para(clave);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(52.0, 52.0), egui::Sense::click());
        let encima = resp.hovered();
        let pulsado = resp.is_pointer_button_down_on();
        if encima {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            ui.ctx().request_repaint();
        }
        let r = 21.0 * chibi::rebote(tiempo, encima, pulsado);
        let centro = rect.center() + egui::vec2(0.0, chibi::salto(tiempo, encima, pulsado));
        let pintor = ui.painter();
        dibujar_sticker_kawaii(pintor, ui.ctx(), clave, centro, r * 2.15);
        if clave != "cerrar" && clave != "panel" {
            pintor.text(centro + egui::vec2(0.0, r * 0.78), egui::Align2::CENTER_CENTER,
                simbolo, egui::FontId::proportional(10.0), color_chibi(estilo.borde));
        }
        resp
    }

    pub struct App {
        estado: Estado,
        ajustes: Ajustes,
        mtime: Option<SystemTime>,
        nuevo_texto: String,
        nuevos_minutos: u64,
        aviso_recordatorio: Option<String>,
        inicio: std::time::Instant,
        texturas: std::collections::HashMap<String, egui::TextureHandle>,
        /// Expresión elegida a mano (clic en la mascota o panel); si no
        /// hay, la cara sigue al estado del agente.
        expresion_manual: Option<Expresion>,
        /// Cuándo caduca la expresión manual del clic (None = hasta que
        /// el agente cambie de estado).
        expresion_hasta: Option<std::time::Instant>,
        ultimo_estado: mascota_ia::modelo::EstadoAgente,
        conexiones: Vec<Conexion>,
        clave_nueva: String,
        aviso_conexiones: Option<String>,
        emocion_manual: Option<Emocion>,
        emocion_hasta: Option<std::time::Instant>,
        pulsado_desde: Option<std::time::Instant>,
        arrastrando: bool,
        tetris: Tetris,
        pong: Pong,
        juego: Option<&'static str>,
        ultimo_tick: std::time::Instant,
        aviso_actualizacion: Option<String>,
        confirmando_actualizacion: bool,
        canal_actualizacion: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
        pomodoro_hasta: Option<i64>,
        mejor_tetris: u64,
        victorias_pong: u64,
        lectura_clima: LecturaClima,
        canal_clima: Option<std::sync::mpsc::Receiver<Result<LecturaClima, String>>>,
        aviso_clima: Option<String>,
        /// Ciudad o código postal que el usuario está escribiendo.
        busqueda_ubicacion: String,
        resultados_ubicacion: Vec<Ubicacion>,
        canal_ubicacion: Option<std::sync::mpsc::Receiver<Result<Vec<Ubicacion>, String>>>,
        editando_ubicacion: bool,
        /// Modo de ventana ya aplicado (panel o suelta) para redimensionar.
        ventana_con_panel: Option<bool>,
        click_through_aplicado: Option<bool>,
        paseo_pausa_hasta: Option<std::time::Instant>,
        ultimo_paseo: std::time::Instant,
        radial_abierto: bool,
        radial_desde: std::time::Instant,
        radial_submenu: Option<Accion>,
        seccion: &'static str,
        busqueda: String,
        bandeja_lanzada: bool,
        bandeja_aviso: Option<String>,
    }

    impl App {
        pub fn nueva(_cc: &eframe::CreationContext<'_>) -> Self {
            let ajustes: Ajustes = std::fs::read_to_string(ruta_ajustes())
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default();
            let (mejor_tetris, victorias_pong) = (ajustes.mejor_tetris, ajustes.victorias_pong);
            // Al abrir siempre solo la mascota suelta, aunque la vez
            // anterior se cerrara con el panel abierto.
            let mut ajustes = ajustes;
            ajustes.panel_abierto = false;
            Self {
                estado: Estado::cargar(),
                ajustes,
                mtime: None,
                nuevo_texto: String::new(),
                nuevos_minutos: 25,
                aviso_recordatorio: None,
                inicio: std::time::Instant::now(),
                texturas: std::collections::HashMap::new(),
                expresion_manual: None,
                expresion_hasta: None,
                ultimo_estado: mascota_ia::modelo::EstadoAgente::Reposo,
                conexiones: conexiones::detectar(),
                clave_nueva: String::new(),
                aviso_conexiones: None,
                emocion_manual: None,
                emocion_hasta: None,
                pulsado_desde: None,
                arrastrando: false,
                tetris: Tetris::default(),
                pong: Pong::default(),
                juego: None,
                ultimo_tick: std::time::Instant::now(),
                aviso_actualizacion: None,
                confirmando_actualizacion: false,
                canal_actualizacion: None,
                pomodoro_hasta: None,
                mejor_tetris,
                victorias_pong,
                lectura_clima: LecturaClima::default(),
                canal_clima: None,
                aviso_clima: None,
                busqueda_ubicacion: String::new(),
                resultados_ubicacion: Vec::new(),
                canal_ubicacion: None,
                editando_ubicacion: false,
                ventana_con_panel: None,
                click_through_aplicado: None,
                paseo_pausa_hasta: None,
                ultimo_paseo: std::time::Instant::now(),
                radial_abierto: false,
                radial_desde: std::time::Instant::now(),
                radial_submenu: None,
                seccion: "inicio",
                busqueda: String::new(),
                bandeja_lanzada: false,
                bandeja_aviso: None,
            }
        }
        fn idioma(&self) -> Idioma {
            Idioma::desde_clave(&self.ajustes.idioma)
        }
        fn guardar_ajustes(&self) {
            let ruta = ruta_ajustes();
            if let Some(dir) = ruta.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(ruta, serde_json::to_string_pretty(&self.ajustes).unwrap_or_default());
        }
        /// ¿Ya hay ciudad confirmada con coordenadas guardadas?
        fn ubicacion_guardada(&self) -> bool {
            self.ajustes.latitud.trim().parse::<f64>().is_ok()
                && self.ajustes.longitud.trim().parse::<f64>().is_ok()
        }
        /// Al activar el clima por primera vez la mascota pide la ciudad.
        fn pedir_ciudad(&mut self) {
            self.ajustes.clima_activo = true;
            self.editando_ubicacion = true;
            self.seccion = "clima";
            self.ajustes.panel_abierto = true;
            self.aviso_clima = Some(t(self.idioma(), "coloca_ciudad").to_string());
            self.guardar_ajustes();
        }
        fn consultar_clima_guardado(&mut self) {
            if let (Ok(lat), Ok(lon)) = (
                self.ajustes.latitud.trim().parse::<f64>(),
                self.ajustes.longitud.trim().parse::<f64>(),
            ) {
                let (tx, rx) = std::sync::mpsc::channel();
                self.canal_clima = Some(rx);
                std::thread::spawn(move || { let _ = tx.send(clima::consultar(lat, lon)); });
            }
        }
        fn confirmar_ubicacion(&mut self, u: Ubicacion) {
            self.ajustes.ciudad = u.nombre.clone();
            self.ajustes.region = u.region.clone();
            self.ajustes.pais = u.pais.clone();
            self.ajustes.codigo_postal = u.codigo_postal.clone();
            self.ajustes.zona_horaria = u.zona_horaria.clone();
            self.ajustes.latitud = format!("{}", u.latitud);
            self.ajustes.longitud = format!("{}", u.longitud);
            self.ajustes.clima_activo = true;
            self.editando_ubicacion = false;
            self.resultados_ubicacion.clear();
            self.aviso_clima = Some(format!("{}: {}", t(self.idioma(), "ciudad_guardada"), u.etiqueta()));
            self.guardar_ajustes();
            self.consultar_clima_guardado();
        }
        fn recargar_si_cambio(&mut self) {
            let mtime = std::fs::metadata(modelo::ruta_estado()).and_then(|m| m.modified()).ok();
            if mtime != self.mtime {
                self.mtime = mtime;
                self.estado = Estado::cargar();
            }
        }
        /// Textura del frame sprite (mascota + estado), decodificada una vez.
        fn textura_sprite(
            &mut self,
            ctx: &egui::Context,
            clave: &str,
            estado: mascota_ia::modelo::EstadoAgente,
        ) -> Option<egui::TextureHandle> {
            let nombre = format!("{clave}-{}", estado.clave());
            if let Some(t) = self.texturas.get(&nombre) {
                return Some(t.clone());
            }
            let png = mascotas::sprite_png(clave, estado)?;
            let img = image::load_from_memory(png).ok()?.to_rgba8();
            let (ancho, alto) = (img.width() as usize, img.height() as usize);
            let color = egui::ColorImage::from_rgba_unmultiplied([ancho, alto], img.as_raw());
            let textura = ctx.load_texture(&nombre, color, egui::TextureOptions::LINEAR);
            self.texturas.insert(nombre, textura.clone());
            Some(textura)
        }
        /// Textura del primer plano de cara (mascota + expresión).
        fn textura_cara(
            &mut self,
            ctx: &egui::Context,
            clave: &str,
            expresion: Expresion,
        ) -> Option<egui::TextureHandle> {
            let nombre = format!("cara-{clave}-{}", expresion.clave());
            if let Some(t) = self.texturas.get(&nombre) {
                return Some(t.clone());
            }
            let png = mascotas::cara_png(clave, expresion)?;
            let img = image::load_from_memory(png).ok()?.to_rgba8();
            let (ancho, alto) = (img.width() as usize, img.height() as usize);
            let color = egui::ColorImage::from_rgba_unmultiplied([ancho, alto], img.as_raw());
            let textura = ctx.load_texture(&nombre, color, egui::TextureOptions::LINEAR);
            self.texturas.insert(nombre, textura.clone());
            Some(textura)
        }
        /// Expresión actual: la manual si sigue vigente; si no, la del
        /// estado del agente.
        fn expresion_actual(&mut self) -> Expresion {
            if self.estado.estado != self.ultimo_estado {
                // El agente cambió de estado: la cara vuelve a seguirle.
                self.ultimo_estado = self.estado.estado;
                self.expresion_manual = None;
                self.expresion_hasta = None;
                self.emocion_manual = None;
                self.emocion_hasta = None;
            }
            if let Some(hasta) = self.emocion_hasta {
                if std::time::Instant::now() >= hasta {
                    self.emocion_manual = None;
                    self.emocion_hasta = None;
                }
            }
            if let Some(hasta) = self.expresion_hasta {
                if std::time::Instant::now() >= hasta {
                    self.expresion_manual = None;
                    self.expresion_hasta = None;
                }
            }
            self.expresion_manual
                .unwrap_or_else(|| Expresion::desde_estado(self.estado.estado))
        }
        /// Ejecuta una acción de menú (radial, burbuja, buscador,
        /// bandeja o atajo). La mascota sigue suelta: las secciones
        /// abren el panel junto a ella y al cerrarlo queda solo ella.
        fn ejecutar_accion(&mut self, accion: Accion, ctx: &egui::Context) {
            self.radial_abierto = false;
            self.radial_submenu = None;
            match accion {
                Accion::Hablar => {
                    let actual = self.emocion_manual
                        .unwrap_or_else(|| Emocion::desde_estado(self.estado.estado));
                    let nueva = actual.siguiente();
                    self.emocion_manual = Some(nueva);
                    self.emocion_hasta = Some(std::time::Instant::now() + std::time::Duration::from_secs(6));
                    self.expresion_manual = Some(nueva.expresion());
                    self.expresion_hasta = self.emocion_hasta;
                    if self.ajustes.sonidos { emociones::sonar(nueva); }
                }
                Accion::Tetris => { self.juego = Some("tetris"); self.seccion = "juegos"; self.ajustes.panel_abierto = true; }
                Accion::Pong => { self.juego = Some("pong"); self.seccion = "juegos"; self.ajustes.panel_abierto = true; }
                Accion::Pomodoro => { self.pomodoro_hasta = Some(modelo::ahora_unix() + 25 * 60); self.seccion = "juegos"; self.ajustes.panel_abierto = true; }
                Accion::Panel => { self.ajustes.panel_abierto = !self.ajustes.panel_abierto; }
                Accion::ClickThrough => {
                    self.ajustes.click_through = !self.ajustes.click_through;
                    let _ = ventana::fijar_interactuar(!self.ajustes.click_through);
                }
                Accion::Paseo => { self.ajustes.paseo = !self.ajustes.paseo; }
                Accion::Tema => { self.ajustes.tema = menus::tema_siguiente(&self.ajustes.tema).clave.to_string(); }
                Accion::Cerrar => { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                Accion::Clima => {
                    if self.ubicacion_guardada() {
                        self.seccion = "clima";
                        self.ajustes.panel_abierto = true;
                        self.ajustes.clima_activo = true;
                        self.consultar_clima_guardado();
                    } else {
                        // Primera vez: la mascota pide ciudad o código postal.
                        self.pedir_ciudad();
                    }
                }
                otra => {
                    if let Some(seccion) = otra.seccion() { self.seccion = seccion; }
                    self.ajustes.panel_abierto = true;
                }
            }
            self.guardar_ajustes();
        }
        fn comprobar_recordatorios(&mut self) {
            let vencidos = self.estado.vencidos(modelo::ahora_unix());
            if let Some(r) = vencidos.into_iter().next() {
                self.aviso_recordatorio = Some(r.texto.clone());
                // Aviso del sistema si está disponible; si no, la burbuja basta.
                let _ = std::process::Command::new("notify-send")
                    .args(["MascotaIA", &r.texto])
                    .spawn();
                let _ = self.estado.guardar();
            }
        }
    }

    fn color_estado(e: mascota_ia::modelo::EstadoAgente) -> Color32 {
        use mascota_ia::modelo::EstadoAgente::*;
        match e {
            Trabajando => Color32::from_rgb(45, 212, 191),
            Esperando => Color32::from_rgb(250, 204, 21),
            Error => Color32::from_rgb(248, 113, 113),
            Reposo => Color32::from_rgb(148, 163, 184),
            Terminado => Color32::from_rgb(74, 222, 128),
        }
    }

    impl eframe::App for App {
        fn clear_color(&self, _visuales: &egui::Visuals) -> [f32; 4] {
            [0.0, 0.0, 0.0, 0.0] // transparente si el compositor lo permite
        }

        fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            self.recargar_si_cambio();
            self.comprobar_recordatorios();
            // Modo mascota suelta o con panel: la ventana crece al
            // abrir el panel y se encoge al cerrarlo, dejando solo
            // la mascota flotando por la pantalla.
            // Acción externa (menú de bandeja o `mascota-ia accion`).
            if let Some(accion) = menus::accion_pendiente() {
                self.ejecutar_accion(accion, ctx);
            }
            if self.ajustes.menus_avanzados && self.ajustes.menu_bandeja && !self.bandeja_lanzada {
                self.bandeja_lanzada = true;
                if !menus::lanzar_bandeja(self.idioma()) {
                    self.bandeja_aviso = Some(t(self.idioma(), "bandeja_no_disponible").to_string());
                }
            }
            // El radial se cierra solo si nadie lo toca.
            if self.radial_abierto
                && menus::debe_cerrarse(self.radial_desde.elapsed().as_secs_f64(), 9.0)
            {
                self.radial_abierto = false;
                self.radial_submenu = None;
            }
            let ventana_grande = self.ajustes.panel_abierto || self.radial_abierto;
            if self.ventana_con_panel != Some(ventana_grande) {
                self.ventana_con_panel = Some(ventana_grande);
                let [ancho, alto] = ventana::tamano_ventana(ventana_grande, self.ajustes.tamano);
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(ancho, alto)));
            }
            // Click-through opcional: ajuste, tecla F8 dentro de la
            // app, o bandera externa (`mascota-ia interactuar`, para
            // el atajo de Hyprland, porque con click-through la
            // ventana no recibe teclas).
            if ctx.input(|i| i.key_pressed(egui::Key::F8)) {
                self.ajustes.click_through = !self.ajustes.click_through;
                let _ = ventana::fijar_interactuar(!self.ajustes.click_through);
                self.guardar_ajustes();
            }
            let click_through = self.ajustes.click_through && !ventana::interactuar_activado();
            if self.click_through_aplicado != Some(click_through) {
                self.click_through_aplicado = Some(click_through);
                ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(click_through));
            }
            // Paseo por la pantalla: mueve la ventana por el borde
            // inferior de esquina a esquina cuando está en reposo,
            // sin panel y sin que David la esté arrastrando. En
            // Wayland el compositor puede ignorar la posición:
            // «Sin verificar» en Hyprland (regla pin en el README).
            if self.ajustes.paseo && !self.ajustes.panel_abierto && !self.radial_abierto && !self.arrastrando
                && self.estado.estado == mascota_ia::modelo::EstadoAgente::Reposo
                && self.paseo_pausa_hasta.map(|h| std::time::Instant::now() >= h).unwrap_or(true)
                && self.ultimo_paseo.elapsed().as_millis() > 600
            {
                self.ultimo_paseo = std::time::Instant::now();
                if let Some(monitor) = ctx.input(|i| i.viewport().monitor_size) {
                    let ventana_tam = ventana::tamano_ventana(false, self.ajustes.tamano);
                    let [x, y] = ventana::posicion_paseo(
                        self.inicio.elapsed().as_secs_f64(),
                        [monitor.x, monitor.y],
                        ventana_tam,
                    );
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x, y)));
                }
            }
            let espera = if self.ajustes.rendimiento && self.juego.is_none()
                && self.estado.estado == mascota_ia::modelo::EstadoAgente::Reposo { 600 } else { 120 };
            ctx.request_repaint_after(std::time::Duration::from_millis(espera));
            if let Some(canal) = &self.canal_actualizacion {
                if let Ok(resultado) = canal.try_recv() {
                    self.canal_actualizacion = None;
                    self.confirmando_actualizacion = false;
                    self.aviso_actualizacion = Some(match resultado {
                        Ok(texto) => texto,
                        Err(texto) => texto,
                    });
                }
            }
            if let Some(canal) = &self.canal_clima {
                if let Ok(resultado) = canal.try_recv() {
                    self.canal_clima = None;
                    match resultado {
                        Ok(lectura) => {
                            self.aviso_clima = Some(format!("{} · {}",
                                lectura.clima.nombre(self.idioma()),
                                lectura.temperatura.map(|t| format!("{t:.0} °C")).unwrap_or_else(|| t(self.idioma(), "sin_lectura").into())));
                            self.lectura_clima = lectura;
                        }
                        Err(e) => self.aviso_clima = Some(e),
                    }
                }
            }
            if let Some(canal) = &self.canal_ubicacion {
                if let Ok(resultado) = canal.try_recv() {
                    self.canal_ubicacion = None;
                    match resultado {
                        Ok(lista) if !lista.is_empty() => {
                            self.resultados_ubicacion = lista;
                            self.aviso_clima = Some(t(self.idioma(), "es_esta_ciudad").to_string());
                        }
                        Ok(_) => {
                            self.resultados_ubicacion.clear();
                            self.aviso_clima = Some(t(self.idioma(), "ciudad_no_encontrada").to_string());
                        }
                        Err(e) => self.aviso_clima = Some(e),
                    }
                }
            }
            // Atajos y teclas de juego.
            let (tecla_t, tecla_p, izq, der, abajo, arriba, espacio) = ctx.input(|i| (
                i.key_pressed(egui::Key::T), i.key_pressed(egui::Key::P),
                i.key_pressed(egui::Key::ArrowLeft), i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::ArrowDown), i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::Space),
            ));
            if tecla_t { self.juego = Some("tetris"); }
            if tecla_p { self.juego = Some("pong"); }
            if self.ajustes.menus_avanzados && !ctx.memory(|m| m.focused().is_some()) {
                let (m, h, g, c, a, w, e, esc, ctrl_k) = ctx.input(|i| (
                    i.key_pressed(egui::Key::M), i.key_pressed(egui::Key::H),
                    i.key_pressed(egui::Key::G), i.key_pressed(egui::Key::C),
                    i.key_pressed(egui::Key::A), i.key_pressed(egui::Key::W),
                    i.key_pressed(egui::Key::E), i.key_pressed(egui::Key::Escape),
                    i.modifiers.ctrl && i.key_pressed(egui::Key::K),
                ));
                if ctrl_k {
                    self.ajustes.panel_abierto = true;
                    self.seccion = "inicio";
                } else if esc {
                    self.radial_abierto = false;
                    self.radial_submenu = None;
                    self.ajustes.panel_abierto = false;
                } else if m {
                    self.radial_abierto = !self.radial_abierto;
                    self.radial_desde = std::time::Instant::now();
                } else if h { self.ejecutar_accion(Accion::Hablar, ctx); }
                else if g { self.ejecutar_accion(Accion::Juegos, ctx); }
                else if c { self.ejecutar_accion(Accion::Conexiones, ctx); }
                else if a { self.ejecutar_accion(Accion::Ajustes, ctx); }
                else if w { self.ejecutar_accion(Accion::Clima, ctx); }
                else if e { self.ejecutar_accion(Accion::Emociones, ctx); }
                if self.radial_abierto {
                    let numero = ctx.input(|i| {
                        [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4,
                         egui::Key::Num5, egui::Key::Num6, egui::Key::Num7, egui::Key::Num8]
                            .iter().position(|k| i.key_pressed(*k))
                    });
                    if let Some(n) = numero {
                        let accion = menus::RADIAL[n].accion;
                        self.ejecutar_accion(accion, ctx);
                    }
                }
            }
            match self.juego {
                Some("tetris") => {
                    if izq { self.tetris.mover(-1); }
                    if der { self.tetris.mover(1); }
                    if abajo { self.tetris.bajar(); }
                    if espacio { self.tetris.soltar(); }
                    if self.ultimo_tick.elapsed().as_millis() > 650 {
                        self.ultimo_tick = std::time::Instant::now();
                        self.tetris.bajar();
                    }
                    if self.tetris.puntos > self.mejor_tetris {
                        self.mejor_tetris = self.tetris.puntos;
                        self.ajustes.mejor_tetris = self.mejor_tetris;
                        self.guardar_ajustes();
                    }
                }
                Some("pong") => {
                    if arriba { self.pong.mover_jugador(-0.08); }
                    if abajo { self.pong.mover_jugador(0.08); }
                    let dt = (self.ultimo_tick.elapsed().as_secs_f32()).min(0.05);
                    self.ultimo_tick = std::time::Instant::now();
                    let antes = self.pong.puntos_jugador;
                    self.pong.avanzar(dt);
                    if self.pong.puntos_jugador > antes {
                        self.victorias_pong += 1;
                        self.ajustes.victorias_pong = self.victorias_pong;
                        self.guardar_ajustes();
                    }
                }
                _ => {}
            }
            let idioma = self.idioma();
            let mascota: Mascota = mascotas::buscar(&self.ajustes.mascota);
            let tiempo = self.inicio.elapsed().as_secs_f64();
            let tema = menus::tema(&self.ajustes.tema);
            let fondo = Color32::from_rgba_unmultiplied(tema.fondo[0], tema.fondo[1], tema.fondo[2], tema.fondo[3]);
            let tarjeta = Color32::from_rgba_unmultiplied(tema.tarjeta[0], tema.tarjeta[1], tema.tarjeta[2], tema.tarjeta[3]);
            let texto = Color32::from_rgb(tema.texto[0], tema.texto[1], tema.texto[2]);
            let tenue = Color32::from_rgb(tema.tenue[0], tema.tenue[1], tema.tenue[2]);
            let acento = Color32::from_rgb(tema.acento[0], tema.acento[1], tema.acento[2]);
            let expresion_base = self.expresion_actual();
            let emocion = if self.pulsado_desde.map(|d| d.elapsed().as_millis() > 450).unwrap_or(false) {
                Emocion::Carino
            } else if self.arrastrando {
                Emocion::Sorprendida
            } else {
                self.emocion_manual.unwrap_or_else(|| Emocion::desde_estado(self.estado.estado))
            };
            let expresion = if self.emocion_manual.is_some() || self.arrastrando || emocion == Emocion::Carino {
                emocion.expresion()
            } else {
                expresion_base
            };
            let cara_burbuja = if mascota.sprite {
                self.textura_cara(ctx, mascota.clave, expresion)
            } else {
                None
            };

            egui::CentralPanel::default()
                .frame(egui::Frame::none())
                .show(ctx, |ui| {
                    ui.visuals_mut().override_text_color = Some(texto);
                    if self.ajustes.botones_chibi {
                        // Resto de botones del panel/ajustes también
                        // redonditos y pastel, coherentes con los chibi.
                        let v = ui.visuals_mut();
                        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered,
                                  &mut v.widgets.active, &mut v.widgets.open] {
                            w.rounding = Rounding::same(16.0);
                            w.expansion = 1.0;
                        }
                        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(255, 214, 232);
                        v.widgets.inactive.bg_fill = Color32::from_rgb(255, 214, 232);
                        v.widgets.inactive.fg_stroke = Stroke::new(1.4_f32, Color32::from_rgb(58, 42, 74));
                        v.widgets.inactive.bg_stroke = Stroke::new(1.6_f32, Color32::from_rgb(244, 114, 182));
                        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(255, 232, 244);
                        v.widgets.hovered.bg_fill = Color32::from_rgb(255, 232, 244);
                        v.widgets.hovered.fg_stroke = Stroke::new(1.4_f32, Color32::from_rgb(58, 42, 74));
                        v.widgets.hovered.bg_stroke = Stroke::new(2.2_f32, Color32::from_rgb(236, 72, 153));
                        v.widgets.active.weak_bg_fill = Color32::from_rgb(255, 205, 220);
                        v.widgets.active.bg_fill = Color32::from_rgb(255, 205, 220);
                        v.widgets.active.fg_stroke = Stroke::new(1.4_f32, Color32::from_rgb(58, 42, 74));
                    }
                    // Burbuja de estado.
                    egui::Frame::none()
                        .fill(fondo)
                        .rounding(Rounding::same(if self.ajustes.botones_chibi { 26.0 } else { 16.0 }))
                        .stroke(Stroke::new(1.0_f32, color_estado(self.estado.estado)))
                        .inner_margin(egui::Margin::same(12.0))
                        .show(ui, |ui| {
                            // Primer plano de cara según estado/expresión.
                            ui.horizontal(|ui| {
                                if let Some(cara) = &cara_burbuja {
                                    let lado_cara = if self.ajustes.panel_abierto { 64.0 } else { 40.0 };
                                    ui.image(egui::load::SizedTexture::new(
                                        cara.id(),
                                        egui::vec2(lado_cara, lado_cara),
                                    ));
                                } else {
                                    let (r, _) = ui.allocate_exact_size(
                                        egui::vec2(64.0, 64.0),
                                        egui::Sense::hover(),
                                    );
                                    arte::dibujar(ui.painter(), r, mascota, self.estado.estado, tiempo);
                                }
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(format!("{} {}", emocion.simbolo(), emocion.nombre(idioma)))
                                            .strong()
                                            .size(14.0),
                                    );
                                    if self.ajustes.frases && self.ajustes.panel_abierto {
                                        ui.label(
                                            RichText::new(emocion.frase_idioma(idioma, (tiempo as usize) / 8))
                                                .color(tenue)
                                                .size(11.0),
                                        );
                                    }
                                });
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("●").color(color_estado(self.estado.estado)));
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {}",
                                        modelo::nombre_agente(&self.estado.agente),
                                        t(idioma, self.estado.estado.clave())
                                    ))
                                    .strong()
                                    .size(15.0),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if boton_redondo_chibi(ui, "✕", "cerrar", self.ajustes.botones_chibi, tiempo).on_hover_text(t(idioma, "cerrar")).clicked() {
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                    if boton_redondo_chibi(ui, "▢", "panel", self.ajustes.botones_chibi, tiempo).on_hover_text(t(idioma, "panel")).clicked() {
                                        self.ajustes.panel_abierto = !self.ajustes.panel_abierto;
                                        self.guardar_ajustes();
                                    }
                                });
                            });
                            if self.ajustes.panel_abierto && !self.estado.tarea.is_empty() {
                                ui.label(RichText::new(&self.estado.tarea).color(tenue).size(12.0));
                            }
                            let mensaje = if self.ajustes.clima_activo && !self.ubicacion_guardada() {
                                format!("☂ {}", t(idioma, "coloca_ciudad"))
                            } else if self.estado.mensaje.is_empty() {
                                t(idioma, "sin_mensaje").to_string()
                            } else {
                                self.estado.mensaje.clone()
                            };
                            ui.label(RichText::new(mensaje).size(14.0));
                            if self.ajustes.menus_avanzados && self.ajustes.acciones_burbuja {
                                ui.horizontal_wrapped(|ui| {
                                    for entrada in menus::BURBUJA {
                                        let etiqueta = format!("{} {}", entrada.icono, t(idioma, entrada.accion.clave()));
                                        if boton_chibi(ui, &etiqueta, entrada.accion.clave(), false, self.ajustes.botones_chibi, tiempo)
                                            .on_hover_text(entrada.atajo)
                                            .clicked()
                                        {
                                            self.ejecutar_accion(entrada.accion, ctx);
                                        }
                                    }
                                });
                            }
                            if self.ajustes.panel_abierto {
                            ui.label(
                                RichText::new(format!(
                                    "{} · {}",
                                    if self.estado.fuente.is_empty() { t(idioma, "sin_lectura") } else { &self.estado.fuente },
                                    modelo::hace_cuanto(self.estado.actualizado_unix, modelo::ahora_unix())
                                ))
                                .color(tenue)
                                .size(11.0),
                            );
                            }
                            if let Some(aviso) = &self.aviso_recordatorio {
                                ui.separator();
                                ui.label(
                                    RichText::new(format!("⏰ {}: {aviso}", t(idioma, "recordatorio")))
                                        .color(Color32::from_rgb(250, 204, 21))
                                        .strong(),
                                );
                                if boton_chibi(ui, t(idioma, "entendido"), "emociones", false, self.ajustes.botones_chibi, tiempo).clicked() {
                                    self.aviso_recordatorio = None;
                                    self.estado.limpiar_avisados();
                                    let _ = self.estado.guardar();
                                }
                            }
                        });

                    // Mascota arrastrable; clic cambia su expresión de cara.
                    let (rect, respuesta) =
                        ui.allocate_exact_size(egui::vec2(ui.available_width(), self.ajustes.tamano), egui::Sense::click_and_drag());
                    if respuesta.drag_started() {
                        self.arrastrando = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if respuesta.drag_stopped() {
                        self.arrastrando = false;
                        // Donde la dejas, se queda un rato antes de pasear.
                        self.paseo_pausa_hasta = Some(
                            std::time::Instant::now() + std::time::Duration::from_secs(60));
                    }
                    if respuesta.is_pointer_button_down_on() {
                        if self.pulsado_desde.is_none() {
                            self.pulsado_desde = Some(std::time::Instant::now());
                        }
                    } else if self.pulsado_desde.take().map(|d| d.elapsed().as_millis() > 450).unwrap_or(false) {
                        // Soltar tras el cariño: corazones un rato más.
                        self.emocion_manual = Some(Emocion::Carino);
                        self.emocion_hasta = Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
                        if self.ajustes.sonidos { emociones::sonar(Emocion::Carino); }
                    }
                    if respuesta.clicked() {
                        // Clic: siguiente emoción durante unos segundos;
                        // luego vuelve a seguir al agente.
                        let nueva = emocion.siguiente();
                        self.emocion_manual = Some(nueva);
                        self.emocion_hasta = Some(
                            std::time::Instant::now() + std::time::Duration::from_secs(5),
                        );
                        self.expresion_manual = Some(nueva.expresion());
                        self.expresion_hasta = self.emocion_hasta;
                        if self.ajustes.sonidos { emociones::sonar(nueva); }
                    }
                    if respuesta.secondary_clicked()
                        && self.ajustes.menus_avanzados && self.ajustes.menu_radial
                    {
                        self.radial_abierto = !self.radial_abierto;
                        self.radial_desde = std::time::Instant::now();
                        self.radial_submenu = None;
                    }
                    if !(self.ajustes.menus_avanzados && self.ajustes.menu_radial) {
                    respuesta.context_menu(|ui| {
                        let etiqueta_panel = if self.ajustes.panel_abierto {
                            t(idioma, "cerrar_panel")
                        } else {
                            t(idioma, "abrir_panel")
                        };
                        if ui.button(etiqueta_panel).clicked() {
                            self.ajustes.panel_abierto = !self.ajustes.panel_abierto;
                            self.guardar_ajustes();
                            ui.close_menu();
                        }
                        if ui.button(t(idioma, "click_through")).clicked() {
                            self.ajustes.click_through = !self.ajustes.click_through;
                            let _ = ventana::fijar_interactuar(!self.ajustes.click_through);
                            self.guardar_ajustes();
                            ui.close_menu();
                        }
                        ui.separator();
                        for m in mascotas::MASCOTAS {
                            if ui.button(m.nombre_es).clicked() {
                                self.ajustes.mascota = m.clave.to_string();
                                self.guardar_ajustes();
                                ui.close_menu();
                            }
                        }
                        ui.separator();
                        if ui.button(t(idioma, "cerrar")).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    }
                    if mascota.sprite {
                        if let Some(textura) = self.textura_sprite(ctx, mascota.clave, self.estado.estado) {
                            // Animación por estado sobre el frame sprite.
                            let (dx, dy, escala) = match self.estado.estado {
                                mascota_ia::modelo::EstadoAgente::Trabajando => {
                                    (0.0, (tiempo * 6.0).sin() as f32 * 5.0, 1.0)
                                }
                                mascota_ia::modelo::EstadoAgente::Esperando => {
                                    ((tiempo * 2.2).sin() as f32 * 6.0, 0.0, 1.0)
                                }
                                mascota_ia::modelo::EstadoAgente::Error => {
                                    ((tiempo * 30.0).sin() as f32 * 2.5, 0.0, 1.0)
                                }
                                mascota_ia::modelo::EstadoAgente::Reposo => {
                                    (0.0, (tiempo * 1.4).sin() as f32 * 3.0, 1.0 + (tiempo * 1.4).sin() as f32 * 0.012)
                                }
                                mascota_ia::modelo::EstadoAgente::Terminado => {
                                    (0.0, -((tiempo * 5.0).sin().abs()) as f32 * 14.0, 1.0)
                                }
                            };
                            let (dx, dy) = if self.ajustes.paseo
                                && self.estado.estado == mascota_ia::modelo::EstadoAgente::Reposo {
                                // Pasea por el borde inferior y se sienta en las esquinas.
                                let paseo = (tiempo * 0.14).sin() as f32;
                                let sentado = if paseo.abs() > 0.92 { 6.0 } else { (tiempo * 7.0).sin().abs() as f32 * 4.0 };
                                (paseo * rect.width() * 0.28, rect.height() * 0.10 + sentado)
                            } else { (dx, dy) };
                            let vida = if self.ajustes.vida { emociones::respiracion(tiempo) } else { 1.0 };
                            let lado = rect.height().min(rect.width()) * escala * vida;
                            let alto = if self.ajustes.vida && emociones::parpadeando(tiempo) { lado * 0.965 } else { lado };
                            let centro = egui::pos2(rect.center().x + dx, rect.center().y + dy);
                            let destino = egui::Rect::from_center_size(centro, egui::vec2(lado, alto));
                            // Sombra suave bajo la mascota.
                            ui.painter().add(egui::Shape::ellipse_filled(
                                egui::pos2(rect.center().x, rect.bottom() - 10.0),
                                egui::vec2(lado * 0.3, 9.0),
                                Color32::from_rgba_unmultiplied(0, 0, 0, 80),
                            ));
                            ui.painter().image(
                                textura.id(),
                                destino,
                                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        } else {
                            arte::dibujar(ui.painter(), rect, mascota, self.estado.estado, tiempo);
                        }
                    } else {
                        arte::dibujar(ui.painter(), rect, mascota, self.estado.estado, tiempo);
                    }
                    if self.ajustes.simbolos {
                        let (r, g, b) = emocion.color_rgb();
                        for i in 0..7 {
                            let fase = tiempo * 0.55 + i as f64 * 0.83;
                            let progreso = (fase % 1.0) as f32;
                            let x = rect.center().x + ((i as f32 - 3.0) * rect.width() * 0.11)
                                + (fase * 3.1).sin() as f32 * 8.0;
                            let y = rect.bottom() - progreso * rect.height() * 0.82;
                            let alfa = ((1.0 - progreso) * 230.0) as u8;
                            ui.painter().text(
                                egui::pos2(x, y),
                                egui::Align2::CENTER_CENTER,
                                emocion.simbolo(),
                                egui::FontId::proportional(17.0 + (i % 3) as f32 * 5.0),
                                Color32::from_rgba_unmultiplied(r, g, b, alfa),
                            );
                        }
                    }
                    {
                        let fecha = modelo::formatear_hora(modelo::ahora_unix());
                        let hora: u32 = fecha.get(11..13).and_then(|h| h.parse().ok()).unwrap_or(12);
                        let momento = MomentoDia::desde_hora(hora);
                        let mut adornos: Vec<&str> = vec![momento.adorno()];
                        if self.ajustes.clima_activo {
                            let adorno = self.lectura_clima.clima.adorno();
                            if !adorno.is_empty() { adornos.push(adorno); }
                            if self.lectura_clima.temperatura.map(|t| t >= 30.0).unwrap_or(false) {
                                adornos.push("🪭");
                            }
                            if self.lectura_clima.viento_kmh.map(|v| v >= 35.0).unwrap_or(false) {
                                adornos.push("💨");
                            }
                            // Lluvia/nieve cayendo sobre la mascota.
                            let particula = self.lectura_clima.clima.particula();
                            if particula == "💧" || particula == "❄" {
                                for i in 0..14 {
                                    let fase = tiempo * 0.9 + i as f64 * 0.37;
                                    let progreso = (fase % 1.0) as f32;
                                    let x = rect.left() + ((i * 53) % 100) as f32 / 100.0 * rect.width();
                                    let y = rect.top() + progreso * rect.height();
                                    ui.painter().text(egui::pos2(x, y), egui::Align2::CENTER_CENTER,
                                        particula, egui::FontId::proportional(18.0), Color32::WHITE);
                                }
                            }
                        }
                        if clima::bateria_baja() { adornos.push("🪫"); }
                        if clima::cpu_caliente() { adornos.push("💦"); }
                        if clima::musica_sonando() { adornos.push("🎵"); }
                        if !self.ajustes.cumpleanos.is_empty()
                            && fecha.get(5..10) == Some(self.ajustes.cumpleanos.as_str()) {
                            adornos.push("🎂");
                        }
                        for (i, adorno) in adornos.iter().enumerate() {
                            ui.painter().text(
                                egui::pos2(rect.left() + 34.0 + i as f32 * 42.0, rect.top() + 26.0),
                                egui::Align2::CENTER_CENTER, *adorno,
                                egui::FontId::proportional(30.0), Color32::WHITE);
                        }
                    }
                    if self.ajustes.temporada {
                        let mes: u32 = modelo::formatear_hora(modelo::ahora_unix())
                            .get(5..7).and_then(|m| m.parse().ok()).unwrap_or(1);
                        let adorno = match mes { 12 => "🎄", 10 => "🎃", 4 => "🌸", 7 | 8 => "☀", _ => "✿" };
                        ui.painter().text(
                            egui::pos2(rect.center().x + rect.width() * 0.18, rect.top() + 24.0),
                            egui::Align2::CENTER_CENTER, adorno,
                            egui::FontId::proportional(30.0), Color32::WHITE,
                        );
                    }
                    if self.ajustes.varias_mascotas {
                        for (i, otra) in mascotas::MASCOTAS.iter().filter(|m| m.sprite && m.clave != mascota.clave).take(2).enumerate() {
                            if let Some(cara) = self.textura_cara(ctx, otra.clave, Expresion::Feliz) {
                                let x = if i == 0 { rect.left() + 42.0 } else { rect.right() - 42.0 };
                                let destino = egui::Rect::from_center_size(
                                    egui::pos2(x, rect.bottom() - 42.0), egui::vec2(76.0, 76.0));
                                ui.painter().image(cara.id(), destino,
                                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                    Color32::WHITE);
                            }
                        }
                    }
                    // Menú radial junto a la mascota suelta: anillo de
                    // acciones rápidas con apertura suave; se cierra
                    // solo a los 9 s, con Esc o al elegir.
                    if self.radial_abierto && self.ajustes.menus_avanzados {
                        let progreso = menus::apertura(self.radial_desde.elapsed().as_secs_f64());
                        let centro = rect.center();
                        let radio = 140.0 * progreso;
                        let pintor = ui.painter().clone();
                        let chibi_activo = self.ajustes.botones_chibi;
                        if chibi_activo {
                            // Centro: sticker kawaii de emociones y etiqueta.
                            dibujar_sticker_kawaii(&pintor, ui.ctx(), "emociones",
                                centro + egui::vec2(0.0, -8.0), 92.0 * progreso);
                            let etiqueta = egui::Rect::from_center_size(
                                centro + egui::vec2(0.0, 42.0 * progreso), egui::vec2(104.0, 22.0));
                            pintor.rect_filled(etiqueta, Rounding::same(11.0),
                                Color32::from_rgba_unmultiplied(255, 241, 248, 238));
                            pintor.rect_stroke(etiqueta, Rounding::same(11.0),
                                Stroke::new(1.6_f32, Color32::from_rgb(236, 72, 153)));
                            pintor.text(etiqueta.center(), egui::Align2::CENTER_CENTER,
                                t(idioma, "menu_principal"), egui::FontId::proportional(11.0),
                                Color32::from_rgb(88, 38, 74));
                        } else {
                            pintor.circle_filled(centro, 46.0 * progreso,
                                Color32::from_rgba_unmultiplied(tema.fondo[0], tema.fondo[1], tema.fondo[2], 220));
                            pintor.circle_stroke(centro, 46.0 * progreso, Stroke::new(2.0_f32, acento));
                            pintor.text(centro + egui::vec2(0.0, -12.0), egui::Align2::CENTER_CENTER,
                                emocion.simbolo(), egui::FontId::proportional(26.0), acento);
                            pintor.text(centro + egui::vec2(0.0, 16.0), egui::Align2::CENTER_CENTER,
                                t(idioma, "menu_principal"), egui::FontId::proportional(11.0), texto);
                        }
                        for (i, entrada) in menus::RADIAL.iter().enumerate() {
                            let [x, y] = menus::posicion_radial(i, menus::RADIAL.len(), [centro.x, centro.y], radio);
                            let boton = egui::Rect::from_center_size(egui::pos2(x, y), egui::vec2(96.0, 104.0));
                            let resp = ui.interact(boton, ui.id().with(("radial", i)), egui::Sense::click());
                            if chibi_activo {
                                // Sticker kawaii ilustrado flotante, con
                                // etiqueta en pastilla y atajo.
                                let estilo = chibi::estilo_para(entrada.accion.clave());
                                let encima = resp.hovered();
                                let pulsado = resp.is_pointer_button_down_on();
                                if encima {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    ui.ctx().request_repaint();
                                }
                                let fase = tiempo + i as f64 * 0.14;
                                let escala = progreso.max(0.2) * chibi::rebote(fase, encima, pulsado);
                                let c = boton.center() + egui::vec2(0.0, -12.0 + chibi::salto(fase, encima, pulsado));
                                dibujar_sticker_kawaii(&pintor, ui.ctx(), entrada.accion.clave(), c, 82.0 * escala);
                                let nombre = t(idioma, entrada.accion.clave());
                                let ancho_etiqueta = (nombre.chars().count() as f32 * 7.2 + 24.0).clamp(58.0, 104.0);
                                let etiqueta = egui::Rect::from_center_size(
                                    boton.center() + egui::vec2(0.0, 39.0), egui::vec2(ancho_etiqueta, 21.0));
                                pintor.rect_filled(etiqueta.translate(egui::vec2(0.0, 2.0)), Rounding::same(10.5),
                                    Color32::from_rgba_unmultiplied(25, 12, 45, 80));
                                pintor.rect_filled(etiqueta, Rounding::same(10.5),
                                    Color32::from_rgba_unmultiplied(255, 251, 253, 242));
                                pintor.rect_stroke(etiqueta, Rounding::same(10.5),
                                    Stroke::new(if encima { 2.4_f32 } else { 1.6_f32 }, color_chibi(estilo.borde)));
                                pintor.text(etiqueta.center(), egui::Align2::CENTER_CENTER, nombre,
                                    egui::FontId::proportional(if nombre.chars().count() > 8 { 10.0 } else { 11.5 }),
                                    color_chibi(estilo.texto));
                                let pastilla = egui::Rect::from_center_size(
                                    c + egui::vec2(34.0 * escala, -34.0 * escala), egui::vec2(19.0, 19.0));
                                pintor.circle_filled(pastilla.center(), 9.5, Color32::WHITE);
                                pintor.circle_stroke(pastilla.center(), 9.5,
                                    Stroke::new(1.5_f32, color_chibi(estilo.borde)));
                                pintor.text(pastilla.center(), egui::Align2::CENTER_CENTER,
                                    entrada.atajo, egui::FontId::proportional(10.0), color_chibi(estilo.texto));
                            } else {
                                let r_boton = if resp.hovered() { 34.0 } else { 29.0 } * progreso.max(0.2);
                                pintor.circle_filled(boton.center(), r_boton, tarjeta);
                                pintor.circle_stroke(boton.center(), r_boton,
                                    Stroke::new(if resp.hovered() { 2.5_f32 } else { 1.2_f32 }, acento));
                                pintor.text(boton.center() + egui::vec2(0.0, -11.0), egui::Align2::CENTER_CENTER,
                                    entrada.icono, egui::FontId::proportional(19.0), texto);
                                pintor.text(boton.center() + egui::vec2(0.0, 10.0), egui::Align2::CENTER_CENTER,
                                    t(idioma, entrada.accion.clave()), egui::FontId::proportional(10.0), texto);
                                pintor.text(boton.center() + egui::vec2(0.0, 23.0), egui::Align2::CENTER_CENTER,
                                    entrada.atajo, egui::FontId::proportional(9.0), tenue);
                            }
                            if resp.clicked() {
                                self.radial_desde = std::time::Instant::now();
                                match entrada.accion {
                                    Accion::Juegos | Accion::Ajustes | Accion::Mascotas | Accion::Emociones => {
                                        self.radial_submenu = Some(entrada.accion);
                                    }
                                    otra => self.ejecutar_accion(otra, ctx),
                                }
                            }
                        }
                        // Submenú bajo el anillo.
                        if let Some(sub) = self.radial_submenu {
                            let area = egui::Rect::from_min_size(
                                egui::pos2(rect.left() + 8.0, rect.bottom() - 118.0),
                                egui::vec2(rect.width() - 16.0, 112.0));
                            pintor.rect_filled(area, Rounding::same(14.0), fondo);
                            pintor.rect_stroke(area, Rounding::same(14.0), Stroke::new(1.0_f32, acento));
                            let mut hijo = ui.new_child(egui::UiBuilder::new()
                                .max_rect(area.shrink(10.0))
                                .layout(egui::Layout::top_down(egui::Align::Min)));
                            hijo.label(RichText::new(format!("{} · {}", t(idioma, sub.clave()), t(idioma, "menu_principal"))).strong().color(acento));
                            hijo.horizontal_wrapped(|ui| {
                                match sub {
                                    Accion::Mascotas => {
                                        for m in mascotas::MASCOTAS.iter().filter(|m| m.sprite) {
                                            let nombre = match idioma {
                                                Idioma::Es => m.nombre_es,
                                                Idioma::En => m.nombre_en,
                                                Idioma::Zh => m.nombre_zh,
                                            };
                                            if boton_chibi(ui, nombre, "mascotas", self.ajustes.mascota == m.clave, self.ajustes.botones_chibi, tiempo).clicked() {
                                                self.ajustes.mascota = m.clave.to_string();
                                                self.guardar_ajustes();
                                                self.radial_abierto = false;
                                                self.radial_submenu = None;
                                            }
                                        }
                                    }
                                    Accion::Emociones => {
                                        for e in emociones::EMOCIONES {
                                            if boton_chibi(ui, &format!("{} {}", e.simbolo(), e.nombre(idioma)), "emociones", false, self.ajustes.botones_chibi, tiempo).clicked() {
                                                self.emocion_manual = Some(*e);
                                                self.emocion_hasta = None;
                                                self.expresion_manual = Some(e.expresion());
                                                self.expresion_hasta = None;
                                                self.radial_abierto = false;
                                                self.radial_submenu = None;
                                            }
                                        }
                                    }
                                    otra => {
                                        for entrada in menus::submenu(otra) {
                                            let etiqueta = if entrada.atajo.is_empty() {
                                                format!("{} {}", entrada.icono, t(idioma, entrada.accion.clave()))
                                            } else {
                                                format!("{} {} ({})", entrada.icono, t(idioma, entrada.accion.clave()), entrada.atajo)
                                            };
                                            if boton_chibi(ui, &etiqueta, entrada.accion.clave(), false, self.ajustes.botones_chibi, tiempo).clicked() {
                                                self.ejecutar_accion(entrada.accion, ctx);
                                            }
                                        }
                                        if boton_chibi(ui, &format!("▢ {}", t(idioma, "abrir_panel")), "panel", false, self.ajustes.botones_chibi, tiempo).clicked() {
                                            self.ejecutar_accion(otra, ctx);
                                        }
                                    }
                                }
                            });
                        }
                    }
                    if self.ajustes.panel_abierto {
                        ui.label(RichText::new(t(idioma, "carino_ayuda")).color(tenue).size(11.0));
                        ui.label(RichText::new(t(idioma, "suelta_ayuda")).color(tenue).size(11.0));
                    }

                    if !self.ajustes.panel_abierto {
                        return;
                    }
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        egui::Frame::none()
                            .fill(fondo)
                            .rounding(Rounding::same(if self.ajustes.botones_chibi { 26.0 } else { 16.0 }))
                            .inner_margin(egui::Margin::same(12.0))
                            .show(ui, |ui| {
                                // Menú principal por secciones con buscador.
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("⌂ {}", t(idioma, "menu_principal"))).strong().color(acento).size(16.0));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if boton_redondo_chibi(ui, "✕", "cerrar", self.ajustes.botones_chibi, tiempo).clicked() {
                                            self.ajustes.panel_abierto = false;
                                            self.guardar_ajustes();
                                        }
                                    });
                                });
                                ui.add(egui::TextEdit::singleline(&mut self.busqueda)
                                    .hint_text(t(idioma, "buscar_menu"))
                                    .desired_width(f32::INFINITY));
                                if !self.busqueda.trim().is_empty() {
                                    let resultados = menus::buscar(&self.busqueda, idioma);
                                    if resultados.is_empty() {
                                        ui.label(RichText::new(t(idioma, "sin_resultados")).color(tenue));
                                    }
                                    for entrada in resultados {
                                        let etiqueta = if entrada.atajo.is_empty() {
                                            format!("{} {} · {}", entrada.icono, t(idioma, entrada.accion.clave()), t(idioma, entrada.seccion))
                                        } else {
                                            format!("{} {} · {} ({})", entrada.icono, t(idioma, entrada.accion.clave()), t(idioma, entrada.seccion), entrada.atajo)
                                        };
                                        if boton_chibi(ui, &etiqueta, entrada.accion.clave(), false, self.ajustes.botones_chibi, tiempo).clicked() {
                                            self.busqueda.clear();
                                            self.ejecutar_accion(entrada.accion, ctx);
                                        }
                                    }
                                    ui.separator();
                                }
                                ui.horizontal_wrapped(|ui| {
                                    for (clave, icono) in menus::SECCIONES {
                                        let etiqueta = format!("{icono} {}", t(idioma, clave));
                                        if boton_chibi(ui, &etiqueta, clave, self.seccion == *clave, self.ajustes.botones_chibi, tiempo).clicked() {
                                            self.seccion = clave;
                                        }
                                    }
                                });
                                ui.label(RichText::new(t(idioma, "atajos")).color(tenue).size(10.0));
                                ui.separator();
                                if self.seccion == "inicio" {
                                    ui.horizontal_wrapped(|ui| {
                                        for entrada in menus::CATALOGO.iter().take(12) {
                                            let etiqueta = format!("{} {}", entrada.icono, t(idioma, entrada.accion.clave()));
                                            if boton_chibi(ui, &etiqueta, entrada.accion.clave(), false, self.ajustes.botones_chibi, tiempo).on_hover_text(entrada.atajo).clicked() {
                                                self.ejecutar_accion(entrada.accion, ctx);
                                            }
                                        }
                                    });
                                    ui.separator();
                                }
                                if self.seccion == "mascota" {
                                ui.label(RichText::new(t(idioma, "mascota")).strong());
                                ui.horizontal_wrapped(|ui| {
                                    for m in mascotas::MASCOTAS {
                                        let nombre = match idioma {
                                            Idioma::Es => m.nombre_es,
                                            Idioma::En => m.nombre_en,
                                            Idioma::Zh => m.nombre_zh,
                                        };
                                        let elegida = self.ajustes.mascota == m.clave;
                                        let marco = egui::Frame::none()
                                            .fill(if elegida { tarjeta } else { Color32::TRANSPARENT })
                                            .rounding(Rounding::same(16.0))
                                            .stroke(Stroke::new(
                                                if elegida { 2.0_f32 } else { 0.5_f32 },
                                                if elegida {
                                                    color_estado(self.estado.estado)
                                                } else {
                                                    tenue
                                                },
                                            ))
                                            .inner_margin(egui::Margin::same(4.0));
                                        let respuesta = marco
                                            .show(ui, |ui| {
                                                ui.vertical_centered(|ui| {
                                                    if m.sprite {
                                                        // Cara y cuerpo en la tarjeta.
                                                        ui.horizontal(|ui| {
                                                            if let Some(cara) = self.textura_cara(
                                                                ctx,
                                                                m.clave,
                                                                Expresion::Feliz,
                                                            ) {
                                                                ui.image(egui::load::SizedTexture::new(
                                                                    cara.id(),
                                                                    egui::vec2(52.0, 52.0),
                                                                ));
                                                            }
                                                            if let Some(textura) = self.textura_sprite(
                                                                ctx,
                                                                m.clave,
                                                                mascota_ia::modelo::EstadoAgente::Reposo,
                                                            ) {
                                                                ui.image(egui::load::SizedTexture::new(
                                                                    textura.id(),
                                                                    egui::vec2(52.0, 52.0),
                                                                ));
                                                            }
                                                        });
                                                    } else {
                                                        let (r, _) = ui.allocate_exact_size(
                                                            egui::vec2(58.0, 58.0),
                                                            egui::Sense::hover(),
                                                        );
                                                        arte::dibujar(
                                                            ui.painter(),
                                                            r,
                                                            *m,
                                                            mascota_ia::modelo::EstadoAgente::Reposo,
                                                            tiempo,
                                                        );
                                                    }
                                                    ui.label(RichText::new(nombre).size(11.0));
                                                });
                                            })
                                            .response;
                                        if respuesta.interact(egui::Sense::click()).clicked() {
                                            self.ajustes.mascota = m.clave.to_string();
                                            self.guardar_ajustes();
                                        }
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label(t(idioma, "tamano"));
                                    let deslizador = ui.add(
                                        egui::Slider::new(&mut self.ajustes.tamano, 140.0..=340.0)
                                            .suffix(" px"),
                                    );
                                    if deslizador.changed() {
                                        self.guardar_ajustes();
                                    }
                                });
                                if mascota.sprite {
                                    ui.separator();
                                    ui.label(RichText::new(t(idioma, "expresiones")).strong());
                                    ui.horizontal_wrapped(|ui| {
                                        for e in mascotas::EXPRESIONES {
                                            let elegida = expresion == *e;
                                            let marco = egui::Frame::none()
                                                .fill(if elegida { tarjeta } else { Color32::TRANSPARENT })
                                                .rounding(Rounding::same(10.0))
                                                .stroke(Stroke::new(
                                                    if elegida { 1.5_f32 } else { 0.5_f32 },
                                                    if elegida {
                                                        color_estado(self.estado.estado)
                                                    } else {
                                                        tenue
                                                    },
                                                ))
                                                .inner_margin(egui::Margin::same(4.0));
                                            let respuesta = marco
                                                .show(ui, |ui| {
                                                    ui.vertical_centered(|ui| {
                                                        if let Some(cara) =
                                                            self.textura_cara(ctx, mascota.clave, *e)
                                                        {
                                                            ui.image(egui::load::SizedTexture::new(
                                                                cara.id(),
                                                                egui::vec2(52.0, 52.0),
                                                            ));
                                                        }
                                                        ui.label(
                                                            RichText::new(t(idioma, e.clave())).size(11.0),
                                                        );
                                                    });
                                                })
                                                .response;
                                            if respuesta.interact(egui::Sense::click()).clicked() {
                                                // Elegida en el panel: se queda hasta
                                                // que el agente cambie de estado.
                                                self.expresion_manual = Some(*e);
                                                self.expresion_hasta = None;
                                            }
                                        }
                                    });
                                }
                                }
                                if self.seccion == "emociones" {
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "emociones")).strong());
                                ui.horizontal_wrapped(|ui| {
                                    for e in emociones::EMOCIONES {
                                        let (r, g, b) = e.color_rgb();
                                        let texto = RichText::new(format!("{} {}", e.simbolo(), e.nombre(idioma)))
                                            .color(Color32::from_rgb(r, g, b));
                                        if ui.selectable_label(emocion == *e, texto).clicked() {
                                            self.emocion_manual = Some(*e);
                                            self.emocion_hasta = None;
                                            self.expresion_manual = Some(e.expresion());
                                            self.expresion_hasta = None;
                                            if self.ajustes.sonidos { emociones::sonar(*e); }
                                        }
                                    }
                                });
                                ui.horizontal_wrapped(|ui| {
                                    let mut cambio = false;
                                    cambio |= ui.checkbox(&mut self.ajustes.simbolos, t(idioma, "simbolos")).changed();
                                    cambio |= ui.checkbox(&mut self.ajustes.frases, t(idioma, "frases")).changed();
                                    cambio |= ui.checkbox(&mut self.ajustes.sonidos, t(idioma, "sonidos")).changed();
                                    cambio |= ui.checkbox(&mut self.ajustes.vida, t(idioma, "vida")).changed();
                                    if cambio { self.guardar_ajustes(); }
                                });
                                }
                                if self.seccion == "agente" {
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "agente")).strong());
                                ui.horizontal_wrapped(|ui| {
                                    for (clave, nombre) in modelo::AGENTES {
                                        if ui
                                            .selectable_label(self.estado.agente == *clave, *nombre)
                                            .clicked()
                                        {
                                            self.estado.agente = clave.to_string();
                                            let _ = self.estado.guardar();
                                        }
                                    }
                                });
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "uso")).strong());
                                match &self.estado.uso {
                                    Some(u) => {
                                        egui::Frame::none()
                                            .fill(tarjeta)
                                            .rounding(Rounding::same(10.0))
                                            .inner_margin(egui::Margin::same(8.0))
                                            .show(ui, |ui| {
                                                ui.label(format!(
                                                    "{} {} · {} {} · {} {}",
                                                    u.tokens_entrada.map(|n| n.to_string()).unwrap_or_else(|| "—".into()),
                                                    t(idioma, "tokens_entrada"),
                                                    u.tokens_salida.map(|n| n.to_string()).unwrap_or_else(|| "—".into()),
                                                    t(idioma, "tokens_salida"),
                                                    u.total().map(|n| n.to_string()).unwrap_or_else(|| t(self.idioma(), "sin_lectura").into()),
                                                    t(idioma, "tokens_total")
                                                ));
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}: {} · {}",
                                                        t(idioma, "fuente"),
                                                        u.fuente,
                                                        modelo::formatear_hora(u.actualizado_unix)
                                                    ))
                                                    .color(tenue)
                                                    .size(11.0),
                                                );
                                            });
                                    }
                                    None => {
                                        ui.label(RichText::new(t(idioma, "sin_lectura")).color(tenue));
                                    }
                                }
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "recordatorios")).strong());
                                let pendientes: Vec<_> =
                                    self.estado.recordatorios.iter().filter(|r| !r.avisado).cloned().collect();
                                if pendientes.is_empty() {
                                    ui.label(RichText::new(t(idioma, "sin_recordatorios")).color(tenue));
                                }
                                for r in &pendientes {
                                    ui.horizontal(|ui| {
                                        ui.label(format!("⏰ {} · {}", r.texto, modelo::formatear_hora(r.vence_unix)));
                                        if ui.small_button("✕").clicked() {
                                            self.estado.recordatorios.retain(|x| x.id != r.id);
                                            let _ = self.estado.guardar();
                                        }
                                    });
                                }
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.nuevo_texto)
                                            .hint_text(t(idioma, "nuevo_recordatorio"))
                                            .desired_width(170.0),
                                    );
                                    ui.add(egui::DragValue::new(&mut self.nuevos_minutos).range(1..=10_080));
                                    ui.label(t(idioma, "minutos"));
                                    if ui.button(t(idioma, "anadir")).clicked()
                                        && !self.nuevo_texto.trim().is_empty()
                                    {
                                        let texto = self.nuevo_texto.trim().to_string();
                                        self.estado.anadir_recordatorio(&texto, self.nuevos_minutos);
                                        let _ = self.estado.guardar();
                                        self.nuevo_texto.clear();
                                    }
                                });
                                }
                                if self.seccion == "ajustes" {
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "actualizacion")).strong());
                                ui.label(RichText::new(self.aviso_actualizacion.clone().unwrap_or_else(|| t(idioma, "sin_actualizacion").to_string())).color(tenue).size(11.0));
                                ui.horizontal_wrapped(|ui| {
                                    if ui.button(t(idioma, "comprobar_actualizacion")).clicked() {
                                        let (tx, rx) = std::sync::mpsc::channel();
                                        self.canal_actualizacion = Some(rx);
                                        std::thread::spawn(move || {
                                            let _ = tx.send(actualizacion::comprobar().map(|r| {
                                                if r.es_mas_nueva_que(env!("CARGO_PKG_VERSION")) {
                                                    format!("Nueva versión {}: {}", r.version(), r.html_url)
                                                } else {
                                                    format!("Ya tienes la última comprobada ({}).", r.version())
                                                }
                                            }));
                                        });
                                    }
                                    if ui.button(t(idioma, "descargar_actualizacion")).clicked() {
                                        self.confirmando_actualizacion = true;
                                    }
                                });
                                if self.confirmando_actualizacion {
                                    ui.label(RichText::new("Se descargará el zip de la última release, se verificará y se extraerá aparte. Tus ajustes y mascotas no se borran.")
                                        .color(Color32::from_rgb(250, 204, 21)).size(11.0));
                                    if ui.button(t(idioma, "confirmar_actualizacion")).clicked() {
                                        let (tx, rx) = std::sync::mpsc::channel();
                                        self.canal_actualizacion = Some(rx);
                                        std::thread::spawn(move || {
                                            let resultado = actualizacion::comprobar().and_then(|r| {
                                                if !r.es_mas_nueva_que(env!("CARGO_PKG_VERSION")) {
                                                    return Ok(format!("Ya tienes la última comprobada ({}); no se descarga nada.", r.version()));
                                                }
                                                actualizacion::descargar_y_extraer(&r).map(|carpeta| format!(
                                                    "Actualización {} preparada en {}. Compila con cargo build --release dentro; tus ajustes se conservan.",
                                                    r.version(), carpeta.display()))
                                            });
                                            let _ = tx.send(resultado);
                                        });
                                    }
                                }
                                }
                                if self.seccion == "juegos" {
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "juegos")).strong());
                                ui.label(RichText::new(t(idioma, "juegos_ayuda")).color(tenue).size(11.0));
                                ui.horizontal_wrapped(|ui| {
                                    if ui.selectable_label(self.juego == Some("tetris"), t(idioma, "tetris")).clicked() {
                                        self.juego = Some("tetris");
                                    }
                                    if ui.selectable_label(self.juego == Some("pong"), t(idioma, "pong")).clicked() {
                                        self.juego = Some("pong");
                                    }
                                    if ui.button(t(idioma, "reiniciar")).clicked() {
                                        self.tetris = Tetris::default();
                                        self.pong = Pong::default();
                                    }
                                });
                                if self.juego == Some("tetris") {
                                    ui.label(format!("{}: {} · {}", t(idioma, "puntos"), self.tetris.puntos, self.tetris.lineas));
                                    let (rect_juego, _) = ui.allocate_exact_size(egui::vec2(192.0, 336.0), egui::Sense::hover());
                                    let celda = 24.0;
                                    for fila in 0..TETRIS_ALTO {
                                        for col in 0..TETRIS_ANCHO {
                                            let r = egui::Rect::from_min_size(
                                                egui::pos2(rect_juego.left() + col as f32 * celda, rect_juego.top() + fila as f32 * celda),
                                                egui::vec2(celda - 2.0, celda - 2.0));
                                            let activa = self.tetris.tablero[fila][col]
                                                || self.tetris.celdas().contains(&(col as i32, fila as i32));
                                            ui.painter().rect_filled(r, 3.0,
                                                if activa { Color32::from_rgb(45, 212, 191) } else { tarjeta });
                                        }
                                    }
                                    ui.horizontal(|ui| {
                                        if ui.button("←").clicked() { self.tetris.mover(-1); }
                                        if ui.button("↓").clicked() { self.tetris.bajar(); }
                                        if ui.button("→").clicked() { self.tetris.mover(1); }
                                        if ui.button("⤓").clicked() { self.tetris.soltar(); }
                                    });
                                }
                                if self.juego == Some("pong") {
                                    ui.label(format!("{} {} — {} {}", t(idioma, "puntos"), self.pong.puntos_jugador, self.pong.puntos_mascota, mascota.nombre_es));
                                    let (rect_juego, _) = ui.allocate_exact_size(egui::vec2(320.0, 200.0), egui::Sense::hover());
                                    ui.painter().rect_filled(rect_juego, 8.0, tarjeta);
                                    let px = |x: f32| rect_juego.left() + x * rect_juego.width();
                                    let py = |y: f32| rect_juego.top() + y * rect_juego.height();
                                    // Píxel que rebota por las esquinas del campo.
                                    ui.painter().rect_filled(egui::Rect::from_center_size(
                                        egui::pos2(px(self.pong.pelota_x), py(self.pong.pelota_y)), egui::vec2(10.0, 10.0)),
                                        2.0, Color32::from_rgb(250, 204, 21));
                                    ui.painter().rect_filled(egui::Rect::from_center_size(
                                        egui::pos2(px(0.04), py(self.pong.pala_jugador)), egui::vec2(8.0, 56.0)),
                                        3.0, Color32::from_rgb(45, 212, 191));
                                    ui.painter().rect_filled(egui::Rect::from_center_size(
                                        egui::pos2(px(0.96), py(self.pong.pala_mascota)), egui::vec2(8.0, 56.0)),
                                        3.0, Color32::from_rgb(244, 114, 182));
                                    ui.horizontal(|ui| {
                                        if ui.button("↑").clicked() { self.pong.mover_jugador(-0.08); }
                                        if ui.button("↓").clicked() { self.pong.mover_jugador(0.08); }
                                    });
                                }
                                ui.label(RichText::new(format!("{}: Tetris {} · Pong {}",
                                    t(idioma, "logros"), self.mejor_tetris, self.victorias_pong)).color(tenue).size(11.0));
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "ideas")).strong());
                                ui.label(format!("{}: {}", t(idioma, "reloj"), modelo::formatear_hora(modelo::ahora_unix())));
                                ui.horizontal_wrapped(|ui| {
                                    let mut cambio = false;
                                    cambio |= ui.checkbox(&mut self.ajustes.rendimiento, t(idioma, "rendimiento")).changed();
                                    cambio |= ui.checkbox(&mut self.ajustes.paseo, t(idioma, "paseo")).changed();
                                    cambio |= ui.checkbox(&mut self.ajustes.varias_mascotas, t(idioma, "varias_mascotas")).changed();
                                    cambio |= ui.checkbox(&mut self.ajustes.temporada, t(idioma, "temporada")).changed();
                                    if ui.checkbox(&mut self.ajustes.click_through, t(idioma, "click_through")).changed() {
                                        let _ = ventana::fijar_interactuar(!self.ajustes.click_through);
                                        cambio = true;
                                    }
                                    if cambio { self.guardar_ajustes(); }
                                });
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(t(idioma, "pomodoro")).strong());
                                    if ui.button(t(idioma, "iniciar_pomodoro")).clicked() {
                                        self.pomodoro_hasta = Some(modelo::ahora_unix() + 25 * 60);
                                    }
                                    if let Some(hasta) = self.pomodoro_hasta {
                                        let queda = (hasta - modelo::ahora_unix()).max(0);
                                        ui.label(format!("{:02}:{:02}", queda / 60, queda % 60));
                                        if queda == 0 {
                                            self.pomodoro_hasta = None;
                                            self.emocion_manual = Some(Emocion::Celebrando);
                                            if self.ajustes.sonidos { emociones::sonar(Emocion::Celebrando); }
                                        }
                                    }
                                });
                                }
                                if self.seccion == "clima" {
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "clima")).strong());
                                ui.label(RichText::new(t(idioma, "clima_ayuda")).color(tenue).size(11.0));
                                let antes = self.ajustes.clima_activo;
                                if ui.checkbox(&mut self.ajustes.clima_activo, t(idioma, "activar_clima")).changed() {
                                    if self.ajustes.clima_activo && !antes && !self.ubicacion_guardada() {
                                        // Primera activación: pide ciudad o código postal.
                                        self.pedir_ciudad();
                                    } else {
                                        if self.ajustes.clima_activo { self.consultar_clima_guardado(); }
                                        self.guardar_ajustes();
                                    }
                                }
                                if self.ubicacion_guardada() && !self.editando_ubicacion {
                                    let guardada = Ubicacion {
                                        nombre: self.ajustes.ciudad.clone(),
                                        region: self.ajustes.region.clone(),
                                        pais: self.ajustes.pais.clone(),
                                        codigo_postal: self.ajustes.codigo_postal.clone(),
                                        latitud: self.ajustes.latitud.trim().parse().unwrap_or(0.0),
                                        longitud: self.ajustes.longitud.trim().parse().unwrap_or(0.0),
                                        zona_horaria: self.ajustes.zona_horaria.clone(),
                                    };
                                    ui.label(RichText::new(format!("📍 {}: {}", t(idioma, "ciudad_guardada"), guardada.etiqueta())).strong());
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.button(t(idioma, "actualizar_clima")).clicked() {
                                            self.consultar_clima_guardado();
                                        }
                                        if ui.button(t(idioma, "cambiar_ciudad")).clicked() {
                                            self.editando_ubicacion = true;
                                            self.busqueda_ubicacion.clear();
                                            self.resultados_ubicacion.clear();
                                            self.aviso_clima = Some(t(idioma, "coloca_ciudad").to_string());
                                        }
                                        if ui.button(t(idioma, "borrar_ciudad")).clicked() {
                                            self.ajustes.ciudad.clear();
                                            self.ajustes.region.clear();
                                            self.ajustes.pais.clear();
                                            self.ajustes.codigo_postal.clear();
                                            self.ajustes.zona_horaria.clear();
                                            self.ajustes.latitud.clear();
                                            self.ajustes.longitud.clear();
                                            self.lectura_clima = LecturaClima::default();
                                            self.aviso_clima = Some(t(idioma, "coloca_ciudad").to_string());
                                            self.editando_ubicacion = true;
                                            self.guardar_ajustes();
                                        }
                                    });
                                } else {
                                    // La mascota pide: «Coloca tu ciudad o código postal».
                                    ui.label(RichText::new(format!("☂ {}", t(idioma, "coloca_ciudad"))).strong().size(15.0));
                                    ui.label(RichText::new(t(idioma, "coloca_ciudad_ayuda")).color(tenue).size(11.0));
                                    let mut buscar = false;
                                    ui.horizontal(|ui| {
                                        let campo = ui.add(egui::TextEdit::singleline(&mut self.busqueda_ubicacion)
                                            .hint_text(t(idioma, "coloca_ciudad"))
                                            .desired_width(190.0));
                                        if campo.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                            buscar = true;
                                        }
                                        let etiqueta = if self.canal_ubicacion.is_some() {
                                            t(idioma, "buscando_ciudad")
                                        } else {
                                            t(idioma, "buscar_ciudad")
                                        };
                                        if ui.button(etiqueta).clicked() { buscar = true; }
                                    });
                                    if buscar && self.canal_ubicacion.is_none() {
                                        let consulta = self.busqueda_ubicacion.clone();
                                        let idioma_busqueda = idioma;
                                        let (tx, rx) = std::sync::mpsc::channel();
                                        self.canal_ubicacion = Some(rx);
                                        std::thread::spawn(move || {
                                            let _ = tx.send(clima::buscar_ubicacion(&consulta, idioma_busqueda));
                                        });
                                    }
                                    let resultados = self.resultados_ubicacion.clone();
                                    if !resultados.is_empty() {
                                        ui.label(RichText::new(t(idioma, "es_esta_ciudad")).strong());
                                        for u in resultados {
                                            if ui.button(format!("📍 {}", u.etiqueta())).clicked() {
                                                self.confirmar_ubicacion(u);
                                            }
                                        }
                                    }
                                }
                                ui.label(RichText::new(self.aviso_clima.clone().unwrap_or_else(|| t(idioma, "sin_lectura").to_string())).color(tenue).size(11.0));
                                egui::CollapsingHeader::new(t(idioma, "coordenadas_avanzado")).show(ui, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(t(idioma, "latitud"));
                                        if ui.add(egui::TextEdit::singleline(&mut self.ajustes.latitud).desired_width(80.0)).changed() { self.guardar_ajustes(); }
                                        ui.label(t(idioma, "longitud"));
                                        if ui.add(egui::TextEdit::singleline(&mut self.ajustes.longitud).desired_width(80.0)).changed() { self.guardar_ajustes(); }
                                    });
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(t(idioma, "cumpleanos"));
                                    if ui.add(egui::TextEdit::singleline(&mut self.ajustes.cumpleanos).desired_width(70.0)).changed() { self.guardar_ajustes(); }
                                    ui.label(t(idioma, "cuenta_atras"));
                                    if ui.add(egui::TextEdit::singleline(&mut self.ajustes.cuenta_atras).desired_width(100.0)).changed() { self.guardar_ajustes(); }
                                });
                                }
                                if self.seccion == "conexiones" {
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "conexiones")).strong());
                                ui.label(RichText::new(t(idioma, "conexiones_nota")).color(tenue).size(11.0));
                                ui.label(RichText::new(t(idioma, "google_nota")).color(Color32::from_rgb(250, 204, 21)).size(11.0));
                                if ui.button(t(idioma, "actualizar")).clicked() {
                                    self.conexiones = conexiones::detectar();
                                }
                                for c in self.conexiones.clone() {
                                    egui::Frame::none()
                                        .fill(tarjeta)
                                        .rounding(Rounding::same(10.0))
                                        .inner_margin(egui::Margin::same(8.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let color = if c.mcp_configurado && c.sesion_local {
                                                    Color32::from_rgb(74, 222, 128)
                                                } else if c.instalado || c.sesion_local || c.mcp_configurado {
                                                    Color32::from_rgb(250, 204, 21)
                                                } else {
                                                    tenue
                                                };
                                                ui.label(RichText::new("●").color(color));
                                                ui.label(RichText::new(c.nombre).strong());
                                            });
                                            ui.label(RichText::new(c.estado(idioma)).size(12.0));
                                            ui.label(RichText::new(c.detalle_idioma(idioma)).color(tenue).size(11.0));
                                            ui.horizontal_wrapped(|ui| {
                                                if ui.small_button(t(idioma, "copiar_inicio")).clicked() {
                                                    ui.ctx().copy_text(c.comando_inicio.to_string());
                                                    self.aviso_conexiones = Some(c.comando_inicio.to_string());
                                                }
                                                if ui.small_button(t(idioma, "copiar_mcp")).clicked() {
                                                    ui.ctx().copy_text(c.comando_mcp.to_string());
                                                    self.aviso_conexiones = Some(c.comando_mcp.to_string());
                                                }
                                            });
                                        });
                                    ui.add_space(4.0);
                                }
                                ui.label(RichText::new(t(idioma, "clave_gemini")).strong());
                                ui.label(RichText::new(if conexiones::clave_gemini_guardada() {
                                    t(idioma, "clave_guardada")
                                } else {
                                    t(idioma, "clave_no_guardada")
                                }).color(tenue).size(11.0));
                                ui.horizontal_wrapped(|ui| {
                                    if ui.small_button(t(idioma, "abrir_ai_studio")).clicked() {
                                        let _ = std::process::Command::new("xdg-open")
                                            .arg("https://aistudio.google.com/apikey")
                                            .spawn();
                                    }
                                });
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.clave_nueva)
                                        .password(true)
                                        .hint_text(t(idioma, "pegar_clave"))
                                        .desired_width(300.0),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    if ui.button(t(idioma, "guardar_clave")).clicked() {
                                        match conexiones::guardar_clave_gemini(&self.clave_nueva) {
                                            Ok(ruta) => {
                                                self.clave_nueva.clear();
                                                self.conexiones = conexiones::detectar();
                                                self.aviso_conexiones = Some(format!("{} {}", t(idioma, "clave_guardada_en"), ruta.display()));
                                            }
                                            Err(e) => self.aviso_conexiones = Some(e.to_string()),
                                        }
                                    }
                                    if conexiones::clave_gemini_guardada()
                                        && ui.button(t(idioma, "borrar_clave")).clicked()
                                    {
                                        match conexiones::borrar_clave_gemini() {
                                            Ok(()) => {
                                                self.conexiones = conexiones::detectar();
                                                self.aviso_conexiones = Some(t(idioma, "clave_borrada").into());
                                            }
                                            Err(e) => self.aviso_conexiones = Some(e.to_string()),
                                        }
                                    }
                                });
                                ui.label(RichText::new(t(idioma, "clave_aviso")).color(tenue).size(11.0));
                                if let Some(aviso) = &self.aviso_conexiones {
                                    ui.label(RichText::new(aviso).color(Color32::from_rgb(74, 222, 128)).size(11.0));
                                }
                                }
                                if self.seccion == "ajustes" {
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "menus_avanzados")).strong());
                                ui.horizontal_wrapped(|ui| {
                                    let mut cambio = false;
                                    cambio |= ui.checkbox(&mut self.ajustes.menus_avanzados, t(idioma, "menus_avanzados")).changed();
                                    cambio |= ui.checkbox(&mut self.ajustes.menu_radial, t(idioma, "menu_radial")).changed();
                                    cambio |= ui.checkbox(&mut self.ajustes.acciones_burbuja, t(idioma, "acciones_burbuja")).changed();
                                    cambio |= ui.checkbox(&mut self.ajustes.botones_chibi, t(idioma, "botones_chibi")).changed();
                                    if ui.checkbox(&mut self.ajustes.menu_bandeja, t(idioma, "menu_bandeja")).changed() {
                                        self.bandeja_lanzada = false;
                                        cambio = true;
                                    }
                                    if cambio { self.guardar_ajustes(); }
                                });
                                if let Some(aviso) = &self.bandeja_aviso {
                                    ui.label(RichText::new(aviso).color(tenue).size(11.0));
                                }
                                ui.label(RichText::new(t(idioma, "radial_ayuda")).color(tenue).size(11.0));
                                ui.label(RichText::new(t(idioma, "botones_chibi_ayuda")).color(tenue).size(11.0));
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(t(idioma, "tema")).strong());
                                    for tema_opcion in menus::TEMAS {
                                        if boton_chibi(ui, t(idioma, tema_opcion.clave), tema_opcion.clave, self.ajustes.tema == tema_opcion.clave, self.ajustes.botones_chibi, tiempo).clicked() {
                                            self.ajustes.tema = tema_opcion.clave.to_string();
                                            self.guardar_ajustes();
                                        }
                                    }
                                });
                                ui.separator();
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(t(idioma, "idioma")).strong());
                                    for (clave, nombre) in [("es", "Español"), ("en", "English"), ("zh-CN", "中文")] {
                                        if boton_chibi(ui, nombre, "panel", self.ajustes.idioma == clave, self.ajustes.botones_chibi, tiempo).clicked() {
                                            self.ajustes.idioma = clave.to_string();
                                            self.guardar_ajustes();
                                        }
                                    }
                                });
                                ui.label(RichText::new(t(idioma, "siempre_visible")).color(tenue).size(11.0));
                                }
                            });
                    });
                });
        }
    }
}
