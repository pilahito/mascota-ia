# Conectar agentes a MascotaIA (MCP)

MascotaIA trae su propio servidor MCP por stdio: el mismo binario con el
modo `mcp`. No necesita cuentas ni nube; el agente lo arranca en tu PC y
le avisa con estas herramientas:

- `mascota_estado` — agente, estado (trabajando / esperando / error /
  reposo / terminado), mensaje y tarea.
- `mascota_uso` — tokens de entrada/salida/total con fuente. Solo
  cifras que el agente conozca de verdad; si no, la mascota dice
  «Sin lectura».
- `mascota_recordatorio` — texto y minutos.
- `mascota_leer` — estado actual que muestra la mascota.

Para iniciar sesión con Google/Gemini/agy y la verdad sobre la clave
API, ver [CONEXIONES-GOOGLE.md](CONEXIONES-GOOGLE.md). Resumen: en agy
entras con tu cuenta Google y usas tu cuota; eso no da una clave API,
que se crea aparte en Google AI Studio.

Primero compila e instala el binario donde quieras, por ejemplo:

```bash
cargo build --release
cp target/release/mascota-ia ~/.local/bin/
mascota-ia &            # la mascota en el escritorio
mascota-ia doctor       # comprobación honesta
```

## Claude (Claude Code)

```bash
claude mcp add mascota-ia -- mascota-ia mcp
```

O en el JSON de servidores MCP de tu cliente Claude:

```json
{
  "mcpServers": {
    "mascota-ia": { "command": "mascota-ia", "args": ["mcp"] }
  }
}
```

Pídele a Claude: «Avisa a la mascota con mascota_estado al empezar,
cuando necesites mi respuesta y al terminar».

## agy (Google Antigravity)

El CLI de Google Antigravity se llama `agy`. Añade el servidor con:

```bash
agy mcp add mascota-ia mascota-ia mcp
agy mcp list
```

O edita `~/.gemini/config/mcp_config.json` (global) o
`.agents/mcp_config.json` (solo un proyecto):

```json
{
  "mcpServers": {
    "mascota-ia": { "command": "mascota-ia", "args": ["mcp"] }
  }
}
```

Dentro de agy, `/mcp` abre el gestor de servidores para recargar y ver
el estado. Al avisar, agy debe usar `"agente": "agy"` en
`mascota_estado`.

## Otros agentes MCP (Codex, Gemini CLI, Cursor, OpenCode…)

Cualquier cliente MCP por stdio sirve: comando `mascota-ia`, argumento
`mcp`. Ejemplos de la misma entrada JSON de arriba; cambia solo el
fichero de configuración de cada cliente. Al avisar, usa tu clave de
agente: `codex`, `gemini`, `cursor`, `opencode` u `otro`.

## Sin MCP: aviso manual

```bash
mascota-ia avisar claude trabajando "Compilando Khaos"
mascota-ia avisar agy esperando "¿Sigo con la release?"
mascota-ia avisar codex terminado "Tests en verde"
```

## Dónde guarda los datos

- Estado compartido: `~/.local/state/mascota-ia/estado.json`
  (o `$XDG_STATE_HOME/mascota-ia/`). La ventana lo vigila y se
  actualiza sola cuando un agente avisa.
- Ajustes (mascota, idioma, panel, emociones): `~/.config/mascota-ia/ajustes.json`.
- Clave API de Gemini opcional: `~/.config/mascota-ia/gemini-api-key.env`
  (permisos 600, solo en tu PC, nunca en GitHub ni en chats).

Nada sale de tu PC.
