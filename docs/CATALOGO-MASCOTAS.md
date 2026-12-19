# Catálogo de mascotas de escritorio existentes

Investigación del 2026-12-19 en GitHub y foros/web. Sirve para copiar
**ideas**, no código ni arte sin licencia libre verificada. MascotaIA es
una implementación propia en Rust con arte vectorial propio dibujado en
código; no reutiliza código ni imágenes de ninguno de estos proyectos.

| Proyecto | Enlace | Licencia | Plataforma | Idea que merece copiarse |
|---|---|---|---|---|
| McPet | https://github.com/songconmaisaix31-design/mcpet | Sin licencia de proyecto (todos los derechos reservados) | Windows, Python/PySide6 | La idea base: mascota MCP que vigila sesiones de agentes, tokens y recordatorios con animación por estado. Solo la idea; nada de su código ni sus imágenes. |
| OpenPets | https://github.com/alterhq/openpets | MIT | macOS | Una sola mascota compartida por muchos agentes (Claude Code, Codex, Cursor, OpenCode…) vía MCP/CLI, con estados de progreso, revisión y finalización. |
| Antigravity Pet | https://github.com/Wlaeg/antigravity-pet | MIT | Windows y macOS | Mascota píxel para Google Antigravity (agy) con 8 mascotas seleccionables, burbujas de estado en vivo y mascotas personalizadas de una imagen. Confirma que «agy» es el CLI de Antigravity. |
| PlayPets | https://github.com/gaerae/playpets | MIT (incluido el arte de `assets/`) | macOS, Windows y Linux | Varias mascotas que animan a Claude Code, Codex, Gemini CLI y Cursor; puente local con token; la mascota se acerca cuando el agente necesita aprobación. |
| desktop-homunculus | https://github.com/not-elm/desktop-homunculus | Rust MIT OR Apache-2.0; TS MIT; assets CC-BY-4.0 | Multiplataforma (Bevy) | Mascota 3D transparente que se sienta en ventanas, se arrastra y se controla por MCP desde Claude Code/Codex. |
| Shijima-Qt | https://github.com/pixelomer/Shijima-Qt | GPL-3.0 (archivado) | Linux (Wayland/X11), macOS, Windows | Motor shimeji clásico: mascotas que pasean e interactúan con ventanas. Archivado, no conviene depender de él. |
| ShimeLinux | https://github.com/BujjuIsABee/shimelinux | BSD-3-Clause | Linux/BSD | Shimeji para Linux compatible con paquetes de imágenes Shimeji-ee; aviso útil: en compositores Wayland tipo tiling (como Hyprland) el comportamiento puede fallar. |
| NeurolingsCE-Qt | https://github.com/qingchenyouforcc/NeurolingsCE-Qt | GPL-3.0 con cláusulas; mascotas CC-BY-NC-SA-4.0 | Windows, Linux, macOS | Tienda de paquetes `.mascot`; ojo: su arte es no comercial (NC), no reutilizable aquí. |
| MikuPet | https://github.com/CharlesWiiFlowers/MikuPet | GPL-3.0 | Windows y Linux (X11/XWayland) | Mascota que sigue la ventana activa; personaje con derechos de terceros, no reutilizable. |
| AI Desktop Pet | https://github.com/akshitireddy/ai-desktop-pet | MIT (código); personajes de terceros | Windows, macOS, Linux | Mascotas que caminan por la barra, persiguen el cursor y conversan; los personajes son de franquicias ajenas, no reutilizables. |
| Antigravity Gemini Pet | https://github.com/MaverickChou/antigravity-gemini-pet | MIT | Windows (plugin Antigravity) | Estado de tarea en vivo dentro de Antigravity, panel de control MCP y Pomodoro; personaje chibi de marca ajena, no reutilizable. |

## Qué se ha aplicado en MascotaIA

- Una mascota compartida por varios agentes (idea de OpenPets/PlayPets):
  Claude, agy (Google Antigravity), Codex, Gemini CLI, Cursor, OpenCode
  y cualquier cliente MCP, todos avisando a la misma mascota.
- Burbuja de estado en vivo y animación por estado (trabajando,
  esperando respuesta, error, reposo, terminado), como McPet y
  Antigravity Pet, con arte propio.
- Varias mascotas seleccionables (idea de Antigravity Pet): Robotito,
  Gato Píxel, Zorro Neón, Fantasma Byte, Dragón Mini y Búho Sabio,
  dibujadas con formas vectoriales propias en Rust.
- Recordatorios locales y contador de tokens honesto, con fuente y
  hora, o «Sin lectura» si ningún agente ha registrado cifras.
- Sin cuentas, sin nube obligatoria, sin pagos ni pedidos de comida.

## Qué no se ha copiado

- Nada de código ni imágenes de McPet (sin licencia).
- Nada de personajes de franquicias (Miku, Genshin, Gemini-chan, etc.).
- Nada de arte CC-BY-NC ni GPL: MascotaIA es MIT con arte propio.
