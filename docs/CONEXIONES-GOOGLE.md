# Conexiones: Google, Gemini, agy, Claude y otros

MascotaIA **nunca te pide la contraseña** ni lee tus tokens. Inicias
sesión dentro de cada agente, como siempre, y la mascota solo detecta
señales locales (binario instalado, configuración conocida, MCP
configurado) y se conecta por MCP para recibir avisos de estado.

## La verdad sobre Google y Gemini

- **agy (Google Antigravity)**: ejecutas `agy`, se abre el navegador,
  inicias sesión con tu cuenta Google (OAuth) y usas la **cuota de tu
  cuenta/plan** (gratis, Pro o Ultra). La sesión queda guardada por agy
  en el llavero del sistema; MascotaIA no la abre ni la copia.
- Eso **no te da una clave API**. Una clave API de Gemini es otra cosa:
  se crea aparte en **Google AI Studio**
  (https://aistudio.google.com/apikey), va ligada a un proyecto de
  Google Cloud y a su cuota/facturación, separada de tu plan personal.
- **Gemini CLI**: con cuenta personal, Google movió el inicio gratuito
  y el de Google AI Pro/Ultra a agy el **18-06-2026**. Gemini CLI
  sigue funcionando con clave API de AI Studio, Vertex AI o licencia
  Gemini Code Assist Standard/Enterprise.
- Iniciar sesión con Google en el navegador **no** hace que MascotaIA
  «pille tu API»: ningún programa serio puede sacar tu clave de una
  sesión del navegador, y MascotaIA no lo intenta.

## Panel «Conexiones»

En el panel de la mascota, la sección **Conexiones** muestra agy,
Google/Gemini CLI, Claude, Codex y OpenCode/otro MCP con estado
honesto: conectado (MCP y sesión local detectados), MCP configurado,
sesión local detectada, instalado o **«Sin lectura» / no detectado**.
Que exista una señal local no garantiza que la sesión siga válida:
si un agente te pide iniciar sesión otra vez, hazlo dentro de él.

Botones por agente: **Copiar inicio** (p. ej. `agy`, `claude`) y
**Copiar conexión MCP** (p. ej. `agy mcp add mascota-ia mascota-ia mcp`,
`claude mcp add mascota-ia -- mascota-ia mcp`). Pega el comando en tu
terminal, inicia sesión en el navegador si te lo pide el agente, y
luego **Volver a detectar**.

También por consola: `mascota-ia conexiones` y `mascota-ia doctor`.

## Clave API de Gemini (opcional)

Si creas una clave en Google AI Studio, puedes guardarla en el panel
Conexiones. Se guarda **solo en tu PC** en
`~/.config/mascota-ia/gemini-api-key.env` con permisos **600** (la
carpeta, 700), nunca se muestra, y puedes borrarla con un botón.
**No la pegues en chats ni la subas a GitHub.**

## Emociones y vida (0.5.0)

10 emociones (feliz, enamorada, orgullosa, curiosa, concentrada,
sorprendida, dormida, enfadada, cariño y celebrando) con símbolos
flotantes (♥ ★ ? ⚙ Z 💢), frases cortas según estado y emoción,
parpadeo y respiración. Clic cambia de emoción, mantener pulsado es
modo cariño ♥ y arrastrar la sorprende. Sonidos suaves opcionales,
**desactivados por defecto**. Todo se puede desactivar en el panel.

## Idiomas

Español (es-ES), English y 中文 (zh-CN) en toda la interfaz, incluidas
Conexiones, emociones y frases. Por defecto se detecta el idioma del
sistema (`LANG`/`LC_ALL`) y el selector del panel se guarda en
`~/.config/mascota-ia/ajustes.json`. Guías:
[README.md](../README.md) · [README.en.md](../README.en.md) ·
[README.zh-CN.md](../README.zh-CN.md).
