//! Textos de la interfaz en español (principal), inglés y chino simplificado.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idioma {
    Es,
    En,
    Zh,
}

impl Idioma {
    pub fn desde_clave(s: &str) -> Self {
        match s {
            "en" => Self::En,
            "zh" | "zh-CN" => Self::Zh,
            _ => Self::Es,
        }
    }
    pub fn desde_locale(locale: &str) -> Self {
        let l = locale.trim().to_lowercase();
        if l.starts_with("zh") { Self::Zh }
        else if l.starts_with("en") { Self::En }
        else { Self::Es }
    }
    pub fn del_sistema() -> Self {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
            if let Ok(v) = std::env::var(var) {
                if !v.trim().is_empty() {
                    return Self::desde_locale(v.split(':').next().unwrap_or("es"));
                }
            }
        }
        Self::Es
    }
    pub fn clave(&self) -> &'static str {
        match self {
            Self::Es => "es",
            Self::En => "en",
            Self::Zh => "zh-CN",
        }
    }
}

pub fn t(idioma: Idioma, clave: &str) -> &'static str {
    let (es, en, zh) = match clave {
        "titulo" => ("MascotaIA", "MascotaIA", "MascotaIA"),
        "trabajando" => ("Trabajando", "Working", "工作中"),
        "esperando" => ("Esperando tu respuesta", "Waiting for you", "等你回复"),
        "error" => ("Algo ha fallado", "Something failed", "出错了"),
        "reposo" => ("En reposo", "Resting", "休息中"),
        "terminado" => ("Terminado", "Finished", "已完成"),
        "sin_lectura" => ("Sin lectura", "No reading", "无数据"),
        "sin_mensaje" => (
            "Todavía ningún agente me ha avisado.",
            "No agent has reported yet.",
            "还没有智能体通知我。",
        ),
        "agente" => ("Agente", "Agent", "智能体"),
        "mascota" => ("Mascota", "Pet", "宠物"),
        "idioma" => ("Idioma", "Language", "语言"),
        "uso" => ("Uso de tokens", "Token usage", "令牌用量"),
        "fuente" => ("Fuente", "Source", "来源"),
        "recordatorios" => ("Recordatorios", "Reminders", "提醒"),
        "nuevo_recordatorio" => ("Nuevo recordatorio…", "New reminder…", "新提醒…"),
        "minutos" => ("min", "min", "分钟"),
        "anadir" => ("Añadir", "Add", "添加"),
        "sin_recordatorios" => ("Sin recordatorios.", "No reminders.", "没有提醒。"),
        "recordatorio" => ("Recordatorio", "Reminder", "提醒"),
        "entendido" => ("Entendido", "Got it", "知道了"),
        "cerrar" => ("Cerrar", "Close", "关闭"),
        "panel" => ("Panel", "Panel", "面板"),
        "abrir_panel" => ("Abrir panel", "Open panel", "打开面板"),
        "cerrar_panel" => ("Cerrar panel (solo mascota)", "Close panel (pet only)", "关闭面板（仅宠物）"),
        "click_through" => (
            "Atravesar clics (click-through): la mascota no estorba; F8 o «mascota-ia interactuar» para tocarla",
            "Click-through: the pet never blocks clicks; F8 or “mascota-ia interactuar” to touch her",
            "点击穿透：宠物不挡点击；按 F8 或运行 mascota-ia interactuar 恢复互动",
        ),
        "suelta_ayuda" => (
            "Clic derecho: panel y opciones. Arrastra para moverla.",
            "Right-click: panel and options. Drag to move her.",
            "右键：面板与选项。拖动移动她。",
        ),
        "siempre_visible" => (
            "Siempre visible (en Hyprland puede necesitar la regla de ventana del README)",
            "Always on top (Hyprland may need the window rule from the README)",
            "始终置顶（Hyprland 可能需要 README 中的窗口规则）",
        ),
        "arrastra" => (
            "La mascota vive suelta por la pantalla, sin pestaña. Clic derecho o botón ▢ para el panel; al cerrarlo queda solo ella.",
            "The pet lives loose on your screen, no tab. Right-click or the ▢ button for the panel; closing it leaves only her.",
            "宠物自由地在屏幕上，没有标签页。右键或 ▢ 按钮打开面板；关闭后只剩她。",
        ),
        "expresiones" => ("Expresiones de cara", "Face expressions", "面部表情"),
        "feliz" => ("Feliz", "Happy", "开心"),
        "guino" => ("Guiño", "Wink", "眨眼"),
        "sorprendida" => ("Sorprendida", "Surprised", "惊讶"),
        "dormida" => ("Dormida", "Sleepy", "困倦"),
        "enfadada" => ("Enfadada", "Angry", "生气"),
        "concentrada" => ("Concentrada", "Focused", "专注"),
        "tamano" => ("Tamaño de la mascota", "Pet size", "宠物大小"),
        "tokens_entrada" => ("entrada", "input", "输入"),
        "tokens_salida" => ("salida", "output", "输出"),
        "tokens_total" => ("total", "total", "总计"),
        "conexiones" => ("Conexiones", "Connections", "连接"),
        "conexiones_nota" => (
            "Inicia sesión dentro de cada agente; MascotaIA nunca te pide la contraseña ni lee tus tokens. Solo detecta señales locales.",
            "Sign in inside each agent; MascotaIA never asks for your password or reads your tokens. It only detects local signs.",
            "在每个智能体内登录；MascotaIA 从不索要密码或读取令牌，只检测本地信号。",
        ),
        "google_nota" => (
            "Con Google en agy usas la cuota de tu cuenta/plan. Eso no te da una clave API: la clave de Gemini se crea aparte en Google AI Studio.",
            "Signing in with Google in agy uses your account/plan quota. It does not give you an API key: a Gemini key is created separately in Google AI Studio.",
            "在 agy 中用 Google 登录使用你的账号/套餐配额。这不会给你 API 密钥：Gemini 密钥需另行在 Google AI Studio 创建。",
        ),
        "copiar_inicio" => ("Copiar inicio", "Copy sign-in", "复制登录命令"),
        "copiar_mcp" => ("Copiar conexión MCP", "Copy MCP setup", "复制 MCP 连接"),
        "actualizar" => ("Volver a detectar", "Detect again", "重新检测"),
        "clave_gemini" => ("Clave API de Gemini (opcional)", "Gemini API key (optional)", "Gemini API 密钥（可选）"),
        "clave_guardada" => (
            "Clave guardada solo en este PC (permisos 600). No se muestra.",
            "Key stored only on this PC (mode 600). It is not shown.",
            "密钥仅保存在此电脑（权限 600），不会显示。",
        ),
        "clave_no_guardada" => (
            "Sin clave guardada en MascotaIA. Sin lectura.",
            "No key stored in MascotaIA. No reading.",
            "MascotaIA 中未保存密钥。无数据。",
        ),
        "pegar_clave" => ("Pega aquí la clave de AI Studio", "Paste your AI Studio key here", "在此粘贴 AI Studio 密钥"),
        "guardar_clave" => ("Guardar solo en este PC", "Store only on this PC", "仅保存在此电脑"),
        "borrar_clave" => ("Borrar clave guardada", "Delete stored key", "删除已保存密钥"),
        "abrir_ai_studio" => ("Abrir Google AI Studio", "Open Google AI Studio", "打开 Google AI Studio"),
        "emociones" => ("Emociones y vida", "Emotions and life", "情绪与活力"),
        "simbolos" => ("Símbolos flotantes", "Floating symbols", "漂浮符号"),
        "frases" => ("Frases de la mascota", "Pet phrases", "宠物短语"),
        "sonidos" => ("Sonidos suaves (opcional)", "Soft sounds (optional)", "轻柔声音（可选）"),
        "vida" => ("Parpadeo y respiración", "Blinking and breathing", "眨眼与呼吸"),
        "carino_ayuda" => (
            "Clic: cambia de emoción. Mantén pulsado: modo cariño ♥. Arrastrar: se sorprende.",
            "Click: change emotion. Hold: affection mode ♥. Drag: she gets surprised.",
            "点击：更换情绪。长按：亲昵模式 ♥。拖动：她会惊讶。",
        ),
        "clave_guardada_en" => ("Guardada en", "Stored at", "已保存在"),
        "clave_borrada" => ("Clave borrada de este PC.", "Key deleted from this PC.", "密钥已从此电脑删除。"),
        "actualizacion" => ("Actualización", "Update", "更新"),
        "comprobar_actualizacion" => ("Comprobar si hay versión nueva", "Check for a new version", "检查新版本"),
        "sin_actualizacion" => ("Sin lectura todavía. Nunca se actualiza sola.", "No reading yet. It never updates by itself.", "尚无数据。绝不会自动更新。"),
        "descargar_actualizacion" => ("Descargar y preparar actualización", "Download and prepare update", "下载并准备更新"),
        "confirmar_actualizacion" => ("Confirmo: descargar ahora", "Confirm: download now", "确认：立即下载"),
        "juegos" => ("Minijuegos con la mascota", "Mini-games with the pet", "与宠物玩小游戏"),
        "tetris" => ("Tetris mini", "Mini Tetris", "迷你俄罗斯方块"),
        "pong" => ("Pong de píxeles", "Pixel Pong", "像素乒乓"),
        "puntos" => ("Puntos", "Score", "分数"),
        "reiniciar" => ("Reiniciar", "Restart", "重新开始"),
        "juegos_ayuda" => ("Tetris: ← → ↓ y espacio. Pong: ↑ ↓. Atajos: T Tetris, P Pong.", "Tetris: ← → ↓ and space. Pong: ↑ ↓. Shortcuts: T Tetris, P Pong.", "俄罗斯方块：← → ↓ 与空格。乒乓：↑ ↓。快捷键：T / P。"),
        "ideas" => ("Ideas y optimización", "Ideas and optimisation", "想法与优化"),
        "rendimiento" => ("Modo rendimiento (pocos FPS en reposo)", "Performance mode (low FPS at rest)", "性能模式（休息时低帧率）"),
        "paseo" => ("Pasea por el borde y se sienta en esquinas", "Walks along the edge and sits in corners", "沿边缘散步并坐在角落"),
        "varias_mascotas" => ("Varias mascotas a la vez", "Several pets at once", "多只宠物同时出现"),
        "temporada" => ("Ropa de temporada", "Seasonal outfit", "季节服装"),
        "pomodoro" => ("Pomodoro con la mascota", "Pomodoro with the pet", "与宠物一起番茄钟"),
        "iniciar_pomodoro" => ("Iniciar 25 min", "Start 25 min", "开始 25 分钟"),
        "logros" => ("Logros locales", "Local achievements", "本地成就"),
        "reloj" => ("Reloj local", "Local clock", "本地时钟"),
        "clima" => ("Clima y hora local", "Local weather and time", "本地天气与时间"),
        "clima_ayuda" => ("Al activarlo te pido tu ciudad o código postal. Nunca rastreada; fuente gratuita Open-Meteo, sin clave.", "When you turn it on I ask for your city or postal code. Never tracked; free Open-Meteo source, no key.", "开启时我会请你填写城市或邮政编码。绝不追踪；免费 Open-Meteo，无需密钥。"),
        "activar_clima" => ("Reaccionar al clima", "React to weather", "对天气做出反应"),
        "ciudad" => ("Ciudad guardada", "Saved city", "已保存城市"),
        "coloca_ciudad" => ("Coloca tu ciudad o código postal", "Enter your city or postal code", "填写你的城市或邮政编码"),
        "coloca_ciudad_ayuda" => ("Escríbelo aquí y elige tu ciudad de la lista. Se guarda solo en tu PC, sin rastreo.", "Type it here and pick your city from the list. Saved only on your PC, no tracking.", "在此填写并从列表中选择你的城市。仅保存在你的电脑上，不追踪。"),
        "buscar_ciudad" => ("Buscar ciudad", "Search city", "搜索城市"),
        "buscando_ciudad" => ("Buscando…", "Searching…", "搜索中…"),
        "es_esta_ciudad" => ("¿Es esta tu ciudad? Tócala para confirmar:", "Is this your city? Tap to confirm:", "这是你的城市吗？点选确认："),
        "ciudad_no_encontrada" => ("No encontré esa ciudad o código postal. Revisa cómo está escrito.", "I couldn't find that city or postal code. Check the spelling.", "找不到该城市或邮政编码，请检查拼写。"),
        "ciudad_guardada" => ("Ciudad guardada en tu PC", "City saved on your PC", "城市已保存在你的电脑上"),
        "cambiar_ciudad" => ("Cambiar ciudad o código postal", "Change city or postal code", "更改城市或邮政编码"),
        "borrar_ciudad" => ("Borrar ciudad guardada", "Delete saved city", "删除已保存城市"),
        "coordenadas_avanzado" => ("Avanzado: latitud y longitud a mano", "Advanced: latitude and longitude by hand", "高级：手动填写经纬度"),
        "latitud" => ("Latitud", "Latitude", "纬度"),
        "longitud" => ("Longitud", "Longitude", "经度"),
        "actualizar_clima" => ("Consultar clima ahora", "Check weather now", "立即查询天气"),
        "cumpleanos" => ("Cumpleaños (MM-DD)", "Birthday (MM-DD)", "生日（MM-DD）"),
        "cuenta_atras" => ("Cuenta atrás (AAAA-MM-DD)", "Countdown (YYYY-MM-DD)", "倒计时（YYYY-MM-DD）"),
        "clave_aviso" => (
            "No pegues la clave en chats ni la subas a GitHub.",
            "Do not paste the key in chats or upload it to GitHub.",
            "不要把密钥粘贴到聊天中，也不要上传到 GitHub。",
        ),

        "hablar" => ("Hablar", "Talk", "说话"),
        "mascotas" => ("Mascotas", "Pets", "宠物们"),
        "ajustes" => ("Ajustes", "Settings", "设置"),
        "inicio" => ("Inicio", "Home", "主页"),
        "click_through_corto" => ("Atravesar clics", "Click-through", "点击穿透"),
        "tema" => ("Tema de la interfaz", "Interface theme", "界面主题"),
        "tema_oscuro" => ("Oscuro", "Dark", "深色"),
        "tema_claro" => ("Claro", "Light", "浅色"),
        "tema_rosa" => ("Rosa", "Pink", "粉色"),
        "tema_violeta" => ("Violeta", "Violet", "紫色"),
        "tema_bosque" => ("Bosque", "Forest", "森林"),
        "menu_principal" => ("Menú principal", "Main menu", "主菜单"),
        "buscar_menu" => ("Buscar en el menú… (Ctrl+K)", "Search the menu… (Ctrl+K)", "搜索菜单…（Ctrl+K）"),
        "sin_resultados" => ("Sin resultados.", "No results.", "无结果。"),
        "menus_avanzados" => ("Menús avanzados", "Advanced menus", "高级菜单"),
        "menu_radial" => ("Menú radial con clic derecho", "Radial menu on right-click", "右键径向菜单"),
        "acciones_burbuja" => ("Acciones rápidas en la burbuja", "Quick actions in the bubble", "气泡快捷操作"),
        "menu_bandeja" => ("Menú de bandeja del sistema (yad)", "System tray menu (yad)", "系统托盘菜单（yad）"),
        "bandeja_no_disponible" => ("Bandeja: Sin lectura (instala yad para el icono).", "Tray: No reading (install yad for the icon).", "托盘：无数据（安装 yad 显示图标）。"),
        "atajos" => ("Atajos: M menú · H hablar · G juegos · C conexiones · A ajustes · W clima · E emociones · Esc cerrar", "Shortcuts: M menu · H talk · G games · C connections · A settings · W weather · E emotions · Esc close", "快捷键：M 菜单 · H 说话 · G 游戏 · C 连接 · A 设置 · W 天气 · E 情绪 · Esc 关闭"),
        "radial_ayuda" => ("Clic derecho: menú radial. Se cierra solo.", "Right-click: radial menu. It closes by itself.", "右键：径向菜单，会自动关闭。"),
        "botones_chibi" => ("Botones kawaii sticker (ilustrados, brillantes, con rebote)", "Kawaii sticker buttons (illustrated, glossy, bouncy)", "Kawaii贴纸按钮（插画风、亮晶晶、会弹跳）"),
        "botones_chibi_ayuda" => ("Desactívalo para volver a los botones normales.", "Turn it off to go back to normal buttons.", "关闭后恢复普通按钮。"),
        _ => return clave_static(clave),
    };
    match idioma {
        Idioma::Es => es,
        Idioma::En => en,
        Idioma::Zh => zh,
    }
}

fn clave_static(clave: &str) -> &'static str {
    // Clave desconocida: se devuelve tal cual filtrando a 'static solo en
    // este camino de error; las claves reales están en la tabla de arriba.
    Box::leak(clave.to_string().into_boxed_str())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tres_idiomas() {
        for clave in ["trabajando", "esperando", "error", "reposo", "sin_lectura"] {
            assert_ne!(t(Idioma::Es, clave), t(Idioma::En, clave));
            assert!(!t(Idioma::Zh, clave).is_empty());
        }
        assert_eq!(Idioma::desde_clave("zh-CN"), Idioma::Zh);
        assert_eq!(Idioma::desde_clave("xx"), Idioma::Es);
        assert_eq!(Idioma::desde_locale("en_US.UTF-8"), Idioma::En);
        assert_eq!(Idioma::desde_locale("zh_CN.UTF-8"), Idioma::Zh);
        assert_eq!(Idioma::desde_locale("es_ES.UTF-8"), Idioma::Es);
    }
}
