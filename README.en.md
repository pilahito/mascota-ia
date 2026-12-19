# MascotaIA

Desktop pet in **Rust** for **Linux/TitanOS** (Wayland/Hyprland) that
shows what your AI agents are doing: working, waiting for you, error,
resting or finished, with a message bubble, local reminders and an
honest token counter. Own implementation inspired by the idea of
[McPet](https://github.com/songconmaisaix31-design/mcpet); no code or
art was copied from it (it has no project licence).

- **Kawaii sticker buttons (0.9.0)**: radial menu, bubble, panel and
  settings use **20 original illustrated anime stickers** with thick
  white outlines, soft shading, crystal shine, floating shadows, pill
  labels and elastic bounce, matching all 5 themes. Turn them off in
  Settings for normal buttons. es/en/zh-CN.
- **16 chibi sprite pets** with a frame per state and **6 face
  expressions** each, plus 6 vector pets. Size adjustable.
- **Emotions and life (0.5.0)**: 10 emotions (happy, in love, proud,
  curious, focused, surprised, sleepy, angry, affection, celebrating)
  with floating symbols (♥ ★ ? ⚙ Z), short phrases, blinking and
  breathing. Click changes emotion, holding is affection mode ♥,
  dragging surprises her. Optional soft sounds, **off by default**.
  Everything can be turned off in the panel.
- **Connections panel (0.5.0)**: agy (Google Antigravity),
  Google/Gemini CLI, Claude, Codex and OpenCode/other MCP with honest
  status or «No reading». Sign in **inside each agent**; MascotaIA
  never asks for your password or reads your tokens.
- **Google truth**: signing in with Google in agy uses your
  account/plan quota; it does **not** give you an API key. A Gemini
  API key is created separately in **Google AI Studio**
  (https://aistudio.google.com/apikey) and can optionally be stored
  only on your PC at `~/.config/mascota-ia/gemini-api-key.env`
  (mode 600, never shown). For personal accounts, Google moved free
  and AI Pro/Ultra Gemini CLI sign-in to agy on **2026-06-18**;
  Gemini CLI continues with an API key, Vertex AI or a Code Assist
  licence. Details in [docs/CONEXIONES-GOOGLE.md](docs/CONEXIONES-GOOGLE.md).
- **In-app update**: checks `pilahito/mcpet` releases, warns about new
  versions and only downloads after explicit confirmation; verifies
  size and SHA-256 when published, extracts separately and never
  deletes settings or pets. Never silent.
- **Mini-games**: mini Tetris and pixel Pong with the pet reacting and
  playing (T/P shortcuts, arrows, space), local achievements saved.
- **Optimised ideas**: performance mode (600 ms repaint at rest vs
  120 ms), walking along the bottom edge and sitting in corners,
  optional several pets, seasonal outfit, local clock, 25-minute
  pomodoro and keyboard shortcuts. All can be turned off.
- **Live local weather and time (0.10.0)**: the first time you turn it on, the pet asks in its bubble “Enter your city or postal code”; type the city or postal code, pick your city from the list to confirm (free Open-Meteo geocoding, no key), saved only on your PC, editable and deletable, never tracked. Location typed by you (never
  tracked), free Open-Meteo source with no key, can be turned off.
  Rain brings an umbrella ☂ and drops, sun sunglasses 🕶, snow a
  scarf 🧣 and flakes, night a moon 🌙, morning yawns, heat a fan,
  wind messy hair; plus birthday 🎂, countdown, low battery 🪫,
  hot CPU 💦 and dancing when music plays 🎵.
- **Own MCP server over stdio** (`mascota-ia mcp`) so agents report
  state, tokens and reminders. Guide:
  [docs/CONECTAR-AGENTES.md](docs/CONECTAR-AGENTES.md).
- **Languages**: Spanish (es-ES), English and 中文 (zh-CN) across the
  whole UI; system language detected by default, selector saved.
- No mandatory accounts or cloud. Data stays on your PC.

```bash
cargo build --release
cp target/release/mascota-ia ~/.local/bin/
mascota-ia                 # the desktop pet
mascota-ia conexiones      # honest connection detection
mascota-ia doctor
claude mcp add mascota-ia -- mascota-ia mcp
agy mcp add mascota-ia mascota-ia mcp
```

The floating transparent window is **unverified** on TitanOS/Hyprland
until tested on the PC. MIT licence; credits in
[CREDITOS.md](CREDITOS.md).

## 0.7.0: advanced menus and polished interface

Radial menu on right-click over the loose pet (talk, games, emotions,
pets, connections, weather, settings, panel; submenus, visible 1–8
shortcuts, smooth opening, auto-close), main menu by sections with
search (Ctrl+K), quick actions in the bubble, 5 coherent themes,
M/H/G/C/A/W/E and Esc shortcuts, optional `yad` tray menu (without
yad: “No reading”). es/en/zh-CN, everything can be switched off; the
pet stays loose with no tab. Also `mascota-ia accion <key>`.

## 0.6.0: loose on your screen, no tab

On launch **only the pet** floats transparently on your desktop with
her small bubble — no tab, no visible panel. She walks along the
bottom edge from corner to corner at rest. The settings/connections/
games panel only appears on **right-click or the discreet ▢ button**;
the window grows to show it and shrinks back to just the pet when you
close it. Optional **click-through** (panel, F8 or right-click) so she
never blocks clicks; bind `mascota-ia interactuar` in Hyprland
(e.g. `SUPER+F8`) to touch her again. Wayland position and
click-through are **unverified** on Hyprland until tested on TitanOS.
