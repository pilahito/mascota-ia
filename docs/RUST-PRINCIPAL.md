# Todo a Rust: estado honesto

MascotaIA ya es **todo Rust**: la mascota, el servidor MCP, los
minijuegos, el clima, las conexiones y el empaquetado de la parte nueva
no usan Python. Lo único en Python es el **McPet original** que vive en
la raíz del fork, intacto y atribuido a su autor.

En este fork, **la versión Rust (`rust/`, MascotaIA) es el proyecto
principal**: es la que se desarrolla, se publica en releases y se
instala. El Python original queda como **referencia histórica** de la
idea y enlace al
[repositorio original](https://github.com/songconmaisaix31-design/mcpet).
No se borra sin orden expresa del dueño del fork: es trabajo ajeno y,
además, el original no declara licencia de proyecto, así que se
mantiene intacto y sin reclamar derechos sobre él.

## Qué funciones del original ya cubre Rust

| McPet original (Python, Windows) | MascotaIA (Rust, Linux) |
| --- | --- |
| Mascota de escritorio animada según estado del agente | Sí: suelta por la pantalla, pasea por esquinas, click-through |
| Servidor MCP por stdio para el agente | Sí: propio, `mascota_estado`, `mascota_uso`, `mascota_recordatorio`, `mascota_leer` |
| Estado de sesiones (trabajando/esperando/error/reposo) | Sí: burbuja con cara, agente, tarea, mensaje, fuente y hace cuánto |
| Contador local de tokens/uso | Sí: con fuente y hora, o «Sin lectura» si nadie registra |
| Recordatorios programados | Sí: locales, con aviso en burbuja y `notify-send` |
| Skins/personajes seleccionables | Sí, y más: mascotas chibi sprite con poses y caras, arte propio |
| Inglés y chino | Sí, y español completo además |
| Instalación portable | Sí: `instalar.sh`, paquete Arch (`makepkg -si`) y `.deb` para `apt` |

## Qué funciones del original NO cubre Rust (a propósito u honesto)

| Función original | Estado en Rust |
| --- | --- |
| McDonald's: cupones, tienda, precios, pedidos | **No, a propósito**: sin cuentas, sin pagos ni pedidos de comida |
| Luckin Coffee: tienda, productos, precios | **No, a propósito**, igual que arriba |
| Libro de nutrición | **No**: no se ha portado; si se quiere, sería nuevo en Rust |
| Saldo/cuota leídos de cuentas (DeepSeek, Orca) | **No**: MascotaIA no lee tokens ni saldos de cuentas; el contador es local y honesto |
| Windows portable (`.exe`, `Start-Pet.vbs`) | **No**: el objetivo es Linux/TitanOS; Windows queda «Sin verificar» |
| Arte y skins del original (DeepSeek, traje McDonald's) | **No se copia**: sin licencia; todo el arte de MascotaIA es propio |
| Recordatorios de comida/café con hora y lugar | Parcial: hay recordatorios locales y clima, sin pedidos |

## Si un día se borra el Python del fork

Decisión del dueño del fork, no automática. Antes de borrar habría que
comprobar que nada de la parte Rust depende de ficheros del original
(hoy no depende: compila y funciona solo desde `rust/`) y dejar en el
README el enlace y el crédito al proyecto original.
