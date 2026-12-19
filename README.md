# MascotaIA

Mascota de escritorio en **Rust** para **Linux/TitanOS** (Wayland/Hyprland)
que muestra qué están haciendo tus agentes de IA: trabajando, esperando
tu respuesta, error, en reposo o terminado, con burbuja de mensaje,
recordatorios locales y contador de tokens honesto.

Es una **implementación propia inspirada en la idea** de
[McPet](https://github.com/songconmaisaix31-design/mcpet) (mascota MCP
para Windows en Python). McPet no tiene licencia de proyecto, así que
**no se ha copiado su código ni sus imágenes**: MascotaIA está escrita
desde cero en Rust y su arte es propio: sprites chibi generados para MascotaIA y mascotas vectoriales dibujadas en código.
El catálogo de mascotas existentes investigadas, con licencias e ideas
aprovechadas, está en [docs/CATALOGO-MASCOTAS.md](docs/CATALOGO-MASCOTAS.md).

## Qué hace

- **Botones kawaii sticker (0.9.0)**: el **menú radial**, la **burbuja**,
  el **panel** y **Ajustes** usan **20 stickers anime ilustrados propios**
  (hablar, juegos, emociones, mascotas, conexiones, clima, ajustes, panel
  y demás acciones), con contorno blanco grueso, sombreado suave, brillo
  cristal, sombra flotante, etiqueta en pastilla y rebote elástico al
  pasar/tocar, coherentes con los 5 temas. En Ajustes se desactivan y
  vuelven los botones normales. es/en/zh-CN.
- **Menús avanzados e interfaz profesional (0.7.0)**: **menú radial**
  con clic derecho sobre la mascota suelta (hablar, juegos, emociones,
  mascotas, conexiones, clima, ajustes y panel, con submenús, atajos
  1–8 visibles, apertura suave y cierre automático a los 9 s),
  **menú principal por secciones con buscador** (Inicio, Mascota,
  Emociones, Agente, Juegos, Clima, Conexiones y Ajustes; Ctrl+K),
  **acciones rápidas en la burbuja**, **5 temas** (oscuro, claro, rosa,
  violeta y bosque) coherentes en burbuja, menús y panel, atajos
  M/H/G/C/A/W/E y Esc, y **menú de bandeja opcional** con `yad`
  (sin yad: «Sin lectura», sin inventar icono). Todo en es/en/zh-CN y
  desactivable en Ajustes; la mascota sigue suelta sin pestaña y los
  menús aparecen junto a ella. También `mascota-ia accion <clave>`.
- **Mascota suelta por la pantalla (0.6.0)**: al abrir **solo se ve
  ella** flotando transparente sobre el escritorio con su burbuja
  pequeña, sin pestaña ni panel visible. Pasea por el borde inferior
  de esquina a esquina en reposo (donde la dejas arrastrando se queda
  un minuto). El panel de ajustes/conexiones/juegos solo aparece con
  **clic derecho o el botón ▢** discreto de la burbuja, la ventana
  crece para enseñarlo y al cerrarlo se encoge dejando solo la
  mascota. **Click-through opcional**: actívalo en el panel, con F8
  o desde el clic derecho y la mascota deja de estorbar a los clics;
  para volver a tocarla, atajo de Hyprland con
  `mascota-ia interactuar` (abajo). Clic para cambiar su expresión.
- **16 mascotas sprite chibi reales** con un frame por estado
  (reposo, trabajando, esperando, error y terminado): **Sirvienta
  Azul** con bandeja, **Robotita**, **Gatita**, **Zorrita**,
  **Dragonita**, **Fantasmita**, **Conejita**, **Brujita**, **Pirata**
  **Astronauta**, **Pingüinita**, **Osita Panda**, **Ranita**, **Unicornia**, **Sirenita** y **Abejita**, arte propio generado para MascotaIA en
  `assets/sprites/`, con animación
  por estado (rebota trabajando, se balancea esperando, tiembla en
  error, respira en reposo y salta al terminar), selector con vista
  previa real y **tamaño ajustable** (140–340 px). Se mantienen las
  6 mascotas vectoriales de la 0.1.0 como opción.
- **Poses de cara y expresiones** (0.4.0): cada mascota sprite tiene
  **6 primeros planos de cara** en `assets/caras/` — feliz, guiño,
  sorprendida, dormida, enfadada y concentrada. La burbuja muestra la
  cara según el estado del agente (trabajando → concentrada, esperando
  → sorprendida, error → enfadada, reposo → dormida, terminado →
  feliz), el selector enseña cara y cuerpo, un **clic en la mascota
  rota su expresión** unos segundos y en el panel puedes elegir la
  expresión que quieras hasta que el agente cambie de estado.
- **Emociones y vida** (0.5.0): 10 emociones (feliz, enamorada,
  orgullosa, curiosa, concentrada, sorprendida, dormida, enfadada,
  cariño y celebrando) con símbolos flotantes ♥ ★ ? ⚙ Z, frases cortas
  según estado y emoción, parpadeo y respiración. Clic cambia de
  emoción, mantener pulsado es modo cariño ♥, arrastrar la sorprende.
  Sonidos suaves opcionales, desactivados por defecto; todo
  desactivable en el panel.
- **Panel Conexiones** (0.5.0): agy, Google/Gemini CLI, Claude, Codex
  y OpenCode/otro MCP con estado honesto o «Sin lectura». Inicias
  sesión dentro de cada agente; MascotaIA nunca pide contraseñas ni
  lee tokens. Con Google en agy usas la cuota de tu cuenta/plan y eso
  **no da una clave API**: la clave de Gemini se crea en Google AI
  Studio y, si quieres, se guarda solo en tu PC con permisos 600.
  Verdad completa y pasos en
  [docs/CONEXIONES-GOOGLE.md](docs/CONEXIONES-GOOGLE.md).
- **Actualización desde la app** (0.5.0): comprueba releases de
  `pilahito/mcpet`, avisa si hay versión nueva y solo descarga tras tu
  confirmación expresa; verifica tamaño y SHA-256 si GitHub lo publica
  y extrae aparte sin borrar ajustes ni mascotas. Nunca silenciosa.
- **Minijuegos**: Tetris mini y Pong de píxeles con la mascota
  reaccionando y jugando (atajos T/P, flechas y espacio), logros
  locales guardados. El píxel rebota por las esquinas del campo de
  juego; flotante por todo el monitor queda «Sin verificar» en
  Wayland/Hyprland.
- **Ideas optimizadas**: modo rendimiento (repaint a 600 ms en reposo
  frente a 120 ms), paseo por el borde inferior sentándose en las
  esquinas, varias mascotas a la vez opcional, ropa de temporada,
  reloj local, pomodoro de 25 min y atajos de teclado. Todo
  desactivable. Binario release medido: 24 MB con los 110 PNG
  incrustados; texturas decodificadas una vez y cacheadas.
- **Clima y hora local vivos (0.10.0)**: al activarlo por primera vez
  la mascota te pide en su burbuja «Coloca tu ciudad o código postal»;
  escribes la ciudad o el código postal, eliges tu ciudad de la lista
  para confirmar (geocodificación gratuita de Open-Meteo, sin clave) y
  se guarda solo en tu PC, editable y borrable, nunca rastreada. Si
  llueve saca paraguas ☂ y caen gotas, sol con gafas 🕶, nieve con
  bufanda 🧣 y copos, noche con luna 🌙, mañana bosteza, calor con
  abanico, viento despeinada; además cumpleaños 🎂, cuenta atrás,
  batería baja 🪫, CPU caliente 💦 y música sonando 🎵 baila.
- **Servidor MCP propio por stdio** en el mismo binario (`mascota-ia mcp`)
  para que los agentes avisen de su estado, registren tokens y creen
  recordatorios. Agentes conocidos: **Claude**, **agy (Google
  Antigravity)**, Codex, Gemini CLI, Cursor, OpenCode y cualquier otro
  cliente MCP. Guía paso a paso en
  [docs/CONECTAR-AGENTES.md](docs/CONECTAR-AGENTES.md).
- **Recordatorios locales** con aviso en la burbuja y `notify-send` si
  está disponible.
- **Contador de uso/tokens local** con fuente y hora. Si ningún agente
  ha registrado cifras, dice **«Sin lectura»**: nunca se inventan datos.
- **Español (es-ES), English y 中文 (zh-CN) completos** en toda la
  interfaz (Conexiones, emociones y frases incluidas), con detección
  del idioma del sistema por defecto y selector guardado. Guías:
  [README.en.md](README.en.md) · [README.zh-CN.md](README.zh-CN.md).
- Sin cuentas, sin nube obligatoria, sin pagos ni pedidos de comida.
  Todo se guarda en tu PC: estado en `~/.local/state/mascota-ia/` y
  ajustes en `~/.config/mascota-ia/`.

## Uso

```bash
cargo build --release
cp target/release/mascota-ia ~/.local/bin/
mascota-ia                 # la mascota en el escritorio
mascota-ia doctor          # comprobación honesta de estado y rutas
mascota-ia conexiones      # detecta sesiones y MCP sin leer secretos
mascota-ia avisar agy esperando "¿Sigo con la release?"
mascota-ia mcp             # servidor MCP (lo arranca el agente)
```

Conectar Claude: `claude mcp add mascota-ia -- mascota-ia mcp`
Conectar agy: `agy mcp add mascota-ia mascota-ia mcp`
Detalle y otros agentes en [docs/CONECTAR-AGENTES.md](docs/CONECTAR-AGENTES.md).

## Hyprland: siempre visible

En Wayland/Hyprland, «siempre encima» y la posición no siempre las
respeta el compositor. Si la mascota queda detrás o con fondo, añade a
tu configuración de Hyprland:

```ini
windowrulev2 = float, class:^(mascota-ia)$
windowrulev2 = pin, class:^(mascota-ia)$
windowrulev2 = noborder, class:^(mascota-ia)$
windowrulev2 = noshadow, class:^(mascota-ia)$
windowrulev2 = noblur, class:^(mascota-ia)$
windowrulev2 = opacity 1 override 1 override, class:^(mascota-ia)$
# Atajo para alternar el click-through y poder tocarla otra vez:
bind = SUPER, F8, exec, mascota-ia interactuar
```

`pin` la mantiene visible en todos los escritorios. La transparencia
depende del compositor y de que la ventana se cree con alfa, como hace
MascotaIA. En Wayland la app no puede imponer su posición: el paseo
por la pantalla y el click-through quedan **«Sin verificar»** en
Hyprland hasta probarlos en TitanOS; si Hyprland ignora la posición,
la mascota se queda donde la dejes y sigue paseando dentro de su
ventana transparente.

## Estado honesto

- Tests de modelo, MCP, idiomas y catálogo: pasan en el entorno de
  compilación (`cargo test`).
- La ventana en TitanOS/Hyprland está **«Sin verificar»** hasta probarla
  en el PC: transparencia, siempre visible, arrastre y avisos.
  Prueba exacta: `cargo run --release` y comprobar que **solo se ve
  la mascota suelta** sin pestaña ni panel, que flota sin fondo y se
  arrastra; clic derecho → Abrir panel, cerrarlo y ver que queda solo
  ella; activar click-through y comprobar que los clics la atraviesan,
  luego `SUPER+F8` (o `mascota-ia interactuar`) para tocarla otra vez;
  `mascota-ia avisar claude trabajando "Prueba"` en otra terminal y ver
  la burbuja cambiar; conectar Claude o agy por MCP.

## Licencia y créditos

MIT. Arte propio; dependencias con sus licencias en
[CREDITOS.md](CREDITOS.md). Proyectos que inspiraron ideas, con autor,
URL y licencia, en [docs/CATALOGO-MASCOTAS.md](docs/CATALOGO-MASCOTAS.md).
