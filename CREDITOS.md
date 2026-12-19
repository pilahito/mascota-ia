# Créditos y licencias

MascotaIA es código y arte propios, con licencia MIT (ver `LICENSE`).
No reutiliza código ni imágenes de McPet ni de ningún otro proyecto de
mascotas; solo ideas generales documentadas en
`docs/CATALOGO-MASCOTAS.md`, donde cada proyecto citado lleva autor,
URL y licencia.

## Dependencias Rust

| Crate | Uso | Licencia |
|---|---|---|
| eframe / egui 0.29.1 (emilk) | Ventana y dibujo de las mascotas | MIT OR Apache-2.0 |
| image 0.25 (image-rs) | Decodificar los PNG sprite incrustados | MIT OR Apache-2.0 |
| serde / serde_json | Estado y ajustes en JSON, mensajes MCP | MIT OR Apache-2.0 |

## Iconos kawaii sticker

Los 20 iconos de `assets/iconos-kawaii/` son arte propio generado para
MascotaIA 0.9.0: stickers anime ilustrados por acción, recortados con
fondo transparente. No proceden de McPet ni de personajes con derechos.

## Arte sprite chibi

Las mascotas Sirvienta Azul, Robotita, Gatita, Zorrita, Dragonita,
Fantasmita, Conejita, Brujita, Pirata, Astronauta, Pingüinita, Osita Panda, Ranita, Unicornia, Sirenita y Abejita
(`assets/sprites/`, 5 frames por mascota: reposo, trabajando,
esperando, error, terminado; y `assets/caras/`, 6 primeros planos de
cara por mascota: feliz, guiño, sorprendida, dormida, enfadada y
concentrada) son personajes originales generados con
herramienta de imágenes para MascotaIA, recortados con fondo
transparente. No son personajes de McPet ni de ninguna obra con
derechos, y se distribuyen con la licencia MIT del proyecto. Las
hojas originales están en `assets-originales/`.

## Inspiración (solo ideas)

- McPet — songconmaisaix31-design — https://github.com/songconmaisaix31-design/mcpet — sin licencia de proyecto; idea de mascota MCP que vigila agentes, tokens y recordatorios. Nada copiado.
- OpenPets — alterhq — https://github.com/alterhq/openpets — MIT; idea de una mascota compartida por varios agentes vía MCP.
- Antigravity Pet — Wlaeg — https://github.com/Wlaeg/antigravity-pet — MIT; idea de varias mascotas seleccionables y burbujas de estado para agy.
- PlayPets — gaerae — https://github.com/gaerae/playpets — MIT; idea de animar al agente y acercarse cuando necesita aprobación.
