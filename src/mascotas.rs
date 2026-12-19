//! Catálogo de mascotas seleccionables. Todo el arte es propio: dieciséis
//! mascotas sprite chibi con frames por estado (assets/sprites) y
//! primeros planos de cara con expresiones (assets/caras), arte propio
//! generado para MascotaIA, y seis vectoriales dibujadas en código.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mascota {
    pub clave: &'static str,
    pub nombre_es: &'static str,
    pub nombre_en: &'static str,
    pub nombre_zh: &'static str,
    /// Color principal RGB.
    pub color: (u8, u8, u8),
    /// Color de acento RGB.
    pub acento: (u8, u8, u8),
    /// true = mascota sprite chibi con frames por estado en assets/sprites;
    /// false = mascota vectorial dibujada en código.
    pub sprite: bool,
}

pub const MASCOTAS: &[Mascota] = &[
    Mascota { clave: "sirvienta-azul", nombre_es: "Sirvienta Azul", nombre_en: "Blue Maid", nombre_zh: "蓝发女仆", color: (59, 110, 246), acento: (147, 197, 253), sprite: true },
    Mascota { clave: "robotita", nombre_es: "Robotita", nombre_en: "Robot Girl", nombre_zh: "机器人少女", color: (226, 232, 240), acento: (45, 212, 191), sprite: true },
    Mascota { clave: "gatita", nombre_es: "Gatita", nombre_en: "Cat Girl", nombre_zh: "猫耳少女", color: (251, 146, 60), acento: (250, 204, 21), sprite: true },
    Mascota { clave: "zorrita", nombre_es: "Zorrita", nombre_en: "Fox Girl", nombre_zh: "狐耳少女", color: (234, 88, 12), acento: (168, 85, 247), sprite: true },
    Mascota { clave: "dragonita", nombre_es: "Dragonita", nombre_en: "Dragon Girl", nombre_zh: "龙少女", color: (110, 231, 183), acento: (244, 114, 182), sprite: true },
    Mascota { clave: "fantasmita", nombre_es: "Fantasmita", nombre_en: "Ghost Girl", nombre_zh: "幽灵少女", color: (196, 181, 253), acento: (139, 92, 246), sprite: true },
    Mascota { clave: "conejita", nombre_es: "Conejita", nombre_en: "Bunny Girl", nombre_zh: "兔耳少女", color: (249, 168, 212), acento: (244, 114, 182), sprite: true },
    Mascota { clave: "brujita", nombre_es: "Brujita", nombre_en: "Little Witch", nombre_zh: "小魔女", color: (124, 58, 237), acento: (250, 204, 21), sprite: true },
    Mascota { clave: "pirata", nombre_es: "Pirata", nombre_en: "Pirate Girl", nombre_zh: "海盗少女", color: (220, 38, 38), acento: (245, 158, 11), sprite: true },
    Mascota { clave: "astronauta", nombre_es: "Astronauta", nombre_en: "Astronaut Girl", nombre_zh: "宇航员少女", color: (45, 212, 191), acento: (251, 146, 60), sprite: true },
    Mascota { clave: "pinguinita", nombre_es: "Pingüinita", nombre_en: "Penguin Girl", nombre_zh: "企鹅少女", color: (56, 150, 220), acento: (251, 146, 60), sprite: true },
    Mascota { clave: "osita-panda", nombre_es: "Osita Panda", nombre_en: "Panda Girl", nombre_zh: "熊猫少女", color: (40, 40, 50), acento: (249, 168, 212), sprite: true },
    Mascota { clave: "ranita", nombre_es: "Ranita", nombre_en: "Frog Girl", nombre_zh: "青蛙少女", color: (74, 190, 90), acento: (249, 168, 212), sprite: true },
    Mascota { clave: "unicornia", nombre_es: "Unicornia", nombre_en: "Unicorn Girl", nombre_zh: "独角兽少女", color: (244, 160, 210), acento: (167, 139, 250), sprite: true },
    Mascota { clave: "sirenita", nombre_es: "Sirenita", nombre_en: "Mermaid Girl", nombre_zh: "美人鱼少女", color: (45, 200, 190), acento: (251, 191, 36), sprite: true },
    Mascota { clave: "abejita", nombre_es: "Abejita", nombre_en: "Bee Girl", nombre_zh: "蜜蜂少女", color: (250, 200, 40), acento: (40, 35, 30), sprite: true },
    Mascota { clave: "robotito-vector", nombre_es: "Robotito (vector)", nombre_en: "Little Robot", nombre_zh: "小机器人", color: (226, 232, 240), acento: (45, 212, 191), sprite: false },
    Mascota { clave: "gato-pixel", nombre_es: "Gato Píxel", nombre_en: "Pixel Cat", nombre_zh: "像素猫", color: (251, 191, 36), acento: (249, 115, 22), sprite: false },
    Mascota { clave: "zorro-neon", nombre_es: "Zorro Neón", nombre_en: "Neon Fox", nombre_zh: "霓虹狐", color: (249, 115, 22), acento: (168, 85, 247), sprite: false },
    Mascota { clave: "fantasma-byte", nombre_es: "Fantasma Byte", nombre_en: "Byte Ghost", nombre_zh: "字节幽灵", color: (224, 231, 255), acento: (99, 102, 241), sprite: false },
    Mascota { clave: "dragon-mini", nombre_es: "Dragón Mini", nombre_en: "Mini Dragon", nombre_zh: "小龙", color: (52, 211, 153), acento: (234, 179, 8), sprite: false },
    Mascota { clave: "buho-sabio", nombre_es: "Búho Sabio", nombre_en: "Wise Owl", nombre_zh: "智慧猫头鹰", color: (180, 83, 9), acento: (253, 224, 71), sprite: false },
];

pub fn buscar(clave: &str) -> Mascota {
    MASCOTAS.iter().find(|m| m.clave == clave).copied().unwrap_or(MASCOTAS[0])
}

/// Expresiones de cara de las mascotas sprite: primeros planos en
/// assets/caras, uno por mascota y expresión.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expresion {
    Feliz,
    Guino,
    Sorprendida,
    Dormida,
    Enfadada,
    Concentrada,
}

pub const EXPRESIONES: &[Expresion] = &[
    Expresion::Feliz,
    Expresion::Guino,
    Expresion::Sorprendida,
    Expresion::Dormida,
    Expresion::Enfadada,
    Expresion::Concentrada,
];

impl Expresion {
    pub fn clave(&self) -> &'static str {
        match self {
            Self::Feliz => "feliz",
            Self::Guino => "guino",
            Self::Sorprendida => "sorprendida",
            Self::Dormida => "dormida",
            Self::Enfadada => "enfadada",
            Self::Concentrada => "concentrada",
        }
    }
    /// Expresión que muestra la cara según el estado del agente.
    pub fn desde_estado(estado: crate::modelo::EstadoAgente) -> Self {
        use crate::modelo::EstadoAgente::*;
        match estado {
            Trabajando => Self::Concentrada,
            Esperando => Self::Sorprendida,
            Error => Self::Enfadada,
            Reposo => Self::Dormida,
            Terminado => Self::Feliz,
        }
    }
    /// Siguiente expresión al hacer clic en la mascota.
    pub fn siguiente(&self) -> Self {
        let i = EXPRESIONES.iter().position(|e| e == self).unwrap_or(0);
        EXPRESIONES[(i + 1) % EXPRESIONES.len()]
    }
}


/// PNG del frame de una mascota sprite para un estado, incrustado en el
/// binario. Arte propio generado para MascotaIA (ver CREDITOS.md).
pub fn sprite_png(clave: &str, estado: crate::modelo::EstadoAgente) -> Option<&'static [u8]> {
    use crate::modelo::EstadoAgente::*;
    let bytes: &[u8] = match (clave, estado) {
        ("sirvienta-azul", Reposo) => include_bytes!("../assets/sprites/sirvienta-azul-reposo.png"),
        ("sirvienta-azul", Trabajando) => include_bytes!("../assets/sprites/sirvienta-azul-trabajando.png"),
        ("sirvienta-azul", Esperando) => include_bytes!("../assets/sprites/sirvienta-azul-esperando.png"),
        ("sirvienta-azul", Error) => include_bytes!("../assets/sprites/sirvienta-azul-error.png"),
        ("sirvienta-azul", Terminado) => include_bytes!("../assets/sprites/sirvienta-azul-terminado.png"),
        ("robotita", Reposo) => include_bytes!("../assets/sprites/robotita-reposo.png"),
        ("robotita", Trabajando) => include_bytes!("../assets/sprites/robotita-trabajando.png"),
        ("robotita", Esperando) => include_bytes!("../assets/sprites/robotita-esperando.png"),
        ("robotita", Error) => include_bytes!("../assets/sprites/robotita-error.png"),
        ("robotita", Terminado) => include_bytes!("../assets/sprites/robotita-terminado.png"),
        ("gatita", Reposo) => include_bytes!("../assets/sprites/gatita-reposo.png"),
        ("gatita", Trabajando) => include_bytes!("../assets/sprites/gatita-trabajando.png"),
        ("gatita", Esperando) => include_bytes!("../assets/sprites/gatita-esperando.png"),
        ("gatita", Error) => include_bytes!("../assets/sprites/gatita-error.png"),
        ("gatita", Terminado) => include_bytes!("../assets/sprites/gatita-terminado.png"),
        ("zorrita", Reposo) => include_bytes!("../assets/sprites/zorrita-reposo.png"),
        ("zorrita", Trabajando) => include_bytes!("../assets/sprites/zorrita-trabajando.png"),
        ("zorrita", Esperando) => include_bytes!("../assets/sprites/zorrita-esperando.png"),
        ("zorrita", Error) => include_bytes!("../assets/sprites/zorrita-error.png"),
        ("zorrita", Terminado) => include_bytes!("../assets/sprites/zorrita-terminado.png"),
        ("dragonita", Reposo) => include_bytes!("../assets/sprites/dragonita-reposo.png"),
        ("dragonita", Trabajando) => include_bytes!("../assets/sprites/dragonita-trabajando.png"),
        ("dragonita", Esperando) => include_bytes!("../assets/sprites/dragonita-esperando.png"),
        ("dragonita", Error) => include_bytes!("../assets/sprites/dragonita-error.png"),
        ("dragonita", Terminado) => include_bytes!("../assets/sprites/dragonita-terminado.png"),
        ("fantasmita", Reposo) => include_bytes!("../assets/sprites/fantasmita-reposo.png"),
        ("fantasmita", Trabajando) => include_bytes!("../assets/sprites/fantasmita-trabajando.png"),
        ("fantasmita", Esperando) => include_bytes!("../assets/sprites/fantasmita-esperando.png"),
        ("fantasmita", Error) => include_bytes!("../assets/sprites/fantasmita-error.png"),
        ("fantasmita", Terminado) => include_bytes!("../assets/sprites/fantasmita-terminado.png"),
        ("conejita", Reposo) => include_bytes!("../assets/sprites/conejita-reposo.png"),
        ("conejita", Trabajando) => include_bytes!("../assets/sprites/conejita-trabajando.png"),
        ("conejita", Esperando) => include_bytes!("../assets/sprites/conejita-esperando.png"),
        ("conejita", Error) => include_bytes!("../assets/sprites/conejita-error.png"),
        ("conejita", Terminado) => include_bytes!("../assets/sprites/conejita-terminado.png"),
        ("brujita", Reposo) => include_bytes!("../assets/sprites/brujita-reposo.png"),
        ("brujita", Trabajando) => include_bytes!("../assets/sprites/brujita-trabajando.png"),
        ("brujita", Esperando) => include_bytes!("../assets/sprites/brujita-esperando.png"),
        ("brujita", Error) => include_bytes!("../assets/sprites/brujita-error.png"),
        ("brujita", Terminado) => include_bytes!("../assets/sprites/brujita-terminado.png"),
        ("pirata", Reposo) => include_bytes!("../assets/sprites/pirata-reposo.png"),
        ("pirata", Trabajando) => include_bytes!("../assets/sprites/pirata-trabajando.png"),
        ("pirata", Esperando) => include_bytes!("../assets/sprites/pirata-esperando.png"),
        ("pirata", Error) => include_bytes!("../assets/sprites/pirata-error.png"),
        ("pirata", Terminado) => include_bytes!("../assets/sprites/pirata-terminado.png"),
        ("astronauta", Reposo) => include_bytes!("../assets/sprites/astronauta-reposo.png"),
        ("astronauta", Trabajando) => include_bytes!("../assets/sprites/astronauta-trabajando.png"),
        ("astronauta", Esperando) => include_bytes!("../assets/sprites/astronauta-esperando.png"),
        ("astronauta", Error) => include_bytes!("../assets/sprites/astronauta-error.png"),
        ("astronauta", Terminado) => include_bytes!("../assets/sprites/astronauta-terminado.png"),
        ("pinguinita", Reposo) => include_bytes!("../assets/sprites/pinguinita-reposo.png"),
        ("pinguinita", Trabajando) => include_bytes!("../assets/sprites/pinguinita-trabajando.png"),
        ("pinguinita", Esperando) => include_bytes!("../assets/sprites/pinguinita-esperando.png"),
        ("pinguinita", Error) => include_bytes!("../assets/sprites/pinguinita-error.png"),
        ("pinguinita", Terminado) => include_bytes!("../assets/sprites/pinguinita-terminado.png"),
        ("osita-panda", Reposo) => include_bytes!("../assets/sprites/osita-panda-reposo.png"),
        ("osita-panda", Trabajando) => include_bytes!("../assets/sprites/osita-panda-trabajando.png"),
        ("osita-panda", Esperando) => include_bytes!("../assets/sprites/osita-panda-esperando.png"),
        ("osita-panda", Error) => include_bytes!("../assets/sprites/osita-panda-error.png"),
        ("osita-panda", Terminado) => include_bytes!("../assets/sprites/osita-panda-terminado.png"),
        ("ranita", Reposo) => include_bytes!("../assets/sprites/ranita-reposo.png"),
        ("ranita", Trabajando) => include_bytes!("../assets/sprites/ranita-trabajando.png"),
        ("ranita", Esperando) => include_bytes!("../assets/sprites/ranita-esperando.png"),
        ("ranita", Error) => include_bytes!("../assets/sprites/ranita-error.png"),
        ("ranita", Terminado) => include_bytes!("../assets/sprites/ranita-terminado.png"),
        ("unicornia", Reposo) => include_bytes!("../assets/sprites/unicornia-reposo.png"),
        ("unicornia", Trabajando) => include_bytes!("../assets/sprites/unicornia-trabajando.png"),
        ("unicornia", Esperando) => include_bytes!("../assets/sprites/unicornia-esperando.png"),
        ("unicornia", Error) => include_bytes!("../assets/sprites/unicornia-error.png"),
        ("unicornia", Terminado) => include_bytes!("../assets/sprites/unicornia-terminado.png"),
        ("sirenita", Reposo) => include_bytes!("../assets/sprites/sirenita-reposo.png"),
        ("sirenita", Trabajando) => include_bytes!("../assets/sprites/sirenita-trabajando.png"),
        ("sirenita", Esperando) => include_bytes!("../assets/sprites/sirenita-esperando.png"),
        ("sirenita", Error) => include_bytes!("../assets/sprites/sirenita-error.png"),
        ("sirenita", Terminado) => include_bytes!("../assets/sprites/sirenita-terminado.png"),
        ("abejita", Reposo) => include_bytes!("../assets/sprites/abejita-reposo.png"),
        ("abejita", Trabajando) => include_bytes!("../assets/sprites/abejita-trabajando.png"),
        ("abejita", Esperando) => include_bytes!("../assets/sprites/abejita-esperando.png"),
        ("abejita", Error) => include_bytes!("../assets/sprites/abejita-error.png"),
        ("abejita", Terminado) => include_bytes!("../assets/sprites/abejita-terminado.png"),
        _ => return None,
    };
    Some(bytes)
}


/// PNG del primer plano de cara de una mascota sprite con una expresión,
/// incrustado en el binario. Arte propio generado para MascotaIA.
pub fn cara_png(clave: &str, expresion: Expresion) -> Option<&'static [u8]> {
    use Expresion::*;
    let bytes: &[u8] = match (clave, expresion) {
        ("sirvienta-azul", Feliz) => include_bytes!("../assets/caras/sirvienta-azul-feliz.png"),
        ("sirvienta-azul", Guino) => include_bytes!("../assets/caras/sirvienta-azul-guino.png"),
        ("sirvienta-azul", Sorprendida) => include_bytes!("../assets/caras/sirvienta-azul-sorprendida.png"),
        ("sirvienta-azul", Dormida) => include_bytes!("../assets/caras/sirvienta-azul-dormida.png"),
        ("sirvienta-azul", Enfadada) => include_bytes!("../assets/caras/sirvienta-azul-enfadada.png"),
        ("sirvienta-azul", Concentrada) => include_bytes!("../assets/caras/sirvienta-azul-concentrada.png"),
        ("robotita", Feliz) => include_bytes!("../assets/caras/robotita-feliz.png"),
        ("robotita", Guino) => include_bytes!("../assets/caras/robotita-guino.png"),
        ("robotita", Sorprendida) => include_bytes!("../assets/caras/robotita-sorprendida.png"),
        ("robotita", Dormida) => include_bytes!("../assets/caras/robotita-dormida.png"),
        ("robotita", Enfadada) => include_bytes!("../assets/caras/robotita-enfadada.png"),
        ("robotita", Concentrada) => include_bytes!("../assets/caras/robotita-concentrada.png"),
        ("gatita", Feliz) => include_bytes!("../assets/caras/gatita-feliz.png"),
        ("gatita", Guino) => include_bytes!("../assets/caras/gatita-guino.png"),
        ("gatita", Sorprendida) => include_bytes!("../assets/caras/gatita-sorprendida.png"),
        ("gatita", Dormida) => include_bytes!("../assets/caras/gatita-dormida.png"),
        ("gatita", Enfadada) => include_bytes!("../assets/caras/gatita-enfadada.png"),
        ("gatita", Concentrada) => include_bytes!("../assets/caras/gatita-concentrada.png"),
        ("zorrita", Feliz) => include_bytes!("../assets/caras/zorrita-feliz.png"),
        ("zorrita", Guino) => include_bytes!("../assets/caras/zorrita-guino.png"),
        ("zorrita", Sorprendida) => include_bytes!("../assets/caras/zorrita-sorprendida.png"),
        ("zorrita", Dormida) => include_bytes!("../assets/caras/zorrita-dormida.png"),
        ("zorrita", Enfadada) => include_bytes!("../assets/caras/zorrita-enfadada.png"),
        ("zorrita", Concentrada) => include_bytes!("../assets/caras/zorrita-concentrada.png"),
        ("dragonita", Feliz) => include_bytes!("../assets/caras/dragonita-feliz.png"),
        ("dragonita", Guino) => include_bytes!("../assets/caras/dragonita-guino.png"),
        ("dragonita", Sorprendida) => include_bytes!("../assets/caras/dragonita-sorprendida.png"),
        ("dragonita", Dormida) => include_bytes!("../assets/caras/dragonita-dormida.png"),
        ("dragonita", Enfadada) => include_bytes!("../assets/caras/dragonita-enfadada.png"),
        ("dragonita", Concentrada) => include_bytes!("../assets/caras/dragonita-concentrada.png"),
        ("fantasmita", Feliz) => include_bytes!("../assets/caras/fantasmita-feliz.png"),
        ("fantasmita", Guino) => include_bytes!("../assets/caras/fantasmita-guino.png"),
        ("fantasmita", Sorprendida) => include_bytes!("../assets/caras/fantasmita-sorprendida.png"),
        ("fantasmita", Dormida) => include_bytes!("../assets/caras/fantasmita-dormida.png"),
        ("fantasmita", Enfadada) => include_bytes!("../assets/caras/fantasmita-enfadada.png"),
        ("fantasmita", Concentrada) => include_bytes!("../assets/caras/fantasmita-concentrada.png"),
        ("conejita", Feliz) => include_bytes!("../assets/caras/conejita-feliz.png"),
        ("conejita", Guino) => include_bytes!("../assets/caras/conejita-guino.png"),
        ("conejita", Sorprendida) => include_bytes!("../assets/caras/conejita-sorprendida.png"),
        ("conejita", Dormida) => include_bytes!("../assets/caras/conejita-dormida.png"),
        ("conejita", Enfadada) => include_bytes!("../assets/caras/conejita-enfadada.png"),
        ("conejita", Concentrada) => include_bytes!("../assets/caras/conejita-concentrada.png"),
        ("brujita", Feliz) => include_bytes!("../assets/caras/brujita-feliz.png"),
        ("brujita", Guino) => include_bytes!("../assets/caras/brujita-guino.png"),
        ("brujita", Sorprendida) => include_bytes!("../assets/caras/brujita-sorprendida.png"),
        ("brujita", Dormida) => include_bytes!("../assets/caras/brujita-dormida.png"),
        ("brujita", Enfadada) => include_bytes!("../assets/caras/brujita-enfadada.png"),
        ("brujita", Concentrada) => include_bytes!("../assets/caras/brujita-concentrada.png"),
        ("pirata", Feliz) => include_bytes!("../assets/caras/pirata-feliz.png"),
        ("pirata", Guino) => include_bytes!("../assets/caras/pirata-guino.png"),
        ("pirata", Sorprendida) => include_bytes!("../assets/caras/pirata-sorprendida.png"),
        ("pirata", Dormida) => include_bytes!("../assets/caras/pirata-dormida.png"),
        ("pirata", Enfadada) => include_bytes!("../assets/caras/pirata-enfadada.png"),
        ("pirata", Concentrada) => include_bytes!("../assets/caras/pirata-concentrada.png"),
        ("astronauta", Feliz) => include_bytes!("../assets/caras/astronauta-feliz.png"),
        ("astronauta", Guino) => include_bytes!("../assets/caras/astronauta-guino.png"),
        ("astronauta", Sorprendida) => include_bytes!("../assets/caras/astronauta-sorprendida.png"),
        ("astronauta", Dormida) => include_bytes!("../assets/caras/astronauta-dormida.png"),
        ("astronauta", Enfadada) => include_bytes!("../assets/caras/astronauta-enfadada.png"),
        ("astronauta", Concentrada) => include_bytes!("../assets/caras/astronauta-concentrada.png"),
        ("pinguinita", Feliz) => include_bytes!("../assets/caras/pinguinita-feliz.png"),
        ("pinguinita", Guino) => include_bytes!("../assets/caras/pinguinita-guino.png"),
        ("pinguinita", Sorprendida) => include_bytes!("../assets/caras/pinguinita-sorprendida.png"),
        ("pinguinita", Dormida) => include_bytes!("../assets/caras/pinguinita-dormida.png"),
        ("pinguinita", Enfadada) => include_bytes!("../assets/caras/pinguinita-enfadada.png"),
        ("pinguinita", Concentrada) => include_bytes!("../assets/caras/pinguinita-concentrada.png"),
        ("osita-panda", Feliz) => include_bytes!("../assets/caras/osita-panda-feliz.png"),
        ("osita-panda", Guino) => include_bytes!("../assets/caras/osita-panda-guino.png"),
        ("osita-panda", Sorprendida) => include_bytes!("../assets/caras/osita-panda-sorprendida.png"),
        ("osita-panda", Dormida) => include_bytes!("../assets/caras/osita-panda-dormida.png"),
        ("osita-panda", Enfadada) => include_bytes!("../assets/caras/osita-panda-enfadada.png"),
        ("osita-panda", Concentrada) => include_bytes!("../assets/caras/osita-panda-concentrada.png"),
        ("ranita", Feliz) => include_bytes!("../assets/caras/ranita-feliz.png"),
        ("ranita", Guino) => include_bytes!("../assets/caras/ranita-guino.png"),
        ("ranita", Sorprendida) => include_bytes!("../assets/caras/ranita-sorprendida.png"),
        ("ranita", Dormida) => include_bytes!("../assets/caras/ranita-dormida.png"),
        ("ranita", Enfadada) => include_bytes!("../assets/caras/ranita-enfadada.png"),
        ("ranita", Concentrada) => include_bytes!("../assets/caras/ranita-concentrada.png"),
        ("unicornia", Feliz) => include_bytes!("../assets/caras/unicornia-feliz.png"),
        ("unicornia", Guino) => include_bytes!("../assets/caras/unicornia-guino.png"),
        ("unicornia", Sorprendida) => include_bytes!("../assets/caras/unicornia-sorprendida.png"),
        ("unicornia", Dormida) => include_bytes!("../assets/caras/unicornia-dormida.png"),
        ("unicornia", Enfadada) => include_bytes!("../assets/caras/unicornia-enfadada.png"),
        ("unicornia", Concentrada) => include_bytes!("../assets/caras/unicornia-concentrada.png"),
        ("sirenita", Feliz) => include_bytes!("../assets/caras/sirenita-feliz.png"),
        ("sirenita", Guino) => include_bytes!("../assets/caras/sirenita-guino.png"),
        ("sirenita", Sorprendida) => include_bytes!("../assets/caras/sirenita-sorprendida.png"),
        ("sirenita", Dormida) => include_bytes!("../assets/caras/sirenita-dormida.png"),
        ("sirenita", Enfadada) => include_bytes!("../assets/caras/sirenita-enfadada.png"),
        ("sirenita", Concentrada) => include_bytes!("../assets/caras/sirenita-concentrada.png"),
        ("abejita", Feliz) => include_bytes!("../assets/caras/abejita-feliz.png"),
        ("abejita", Guino) => include_bytes!("../assets/caras/abejita-guino.png"),
        ("abejita", Sorprendida) => include_bytes!("../assets/caras/abejita-sorprendida.png"),
        ("abejita", Dormida) => include_bytes!("../assets/caras/abejita-dormida.png"),
        ("abejita", Enfadada) => include_bytes!("../assets/caras/abejita-enfadada.png"),
        ("abejita", Concentrada) => include_bytes!("../assets/caras/abejita-concentrada.png"),
        _ => return None,
    };
    Some(bytes)
}

#[cfg(feature = "gui")]
pub mod arte {
    use super::Mascota;
    use crate::modelo::EstadoAgente;
    use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Rounding, Stroke, Vec2};

    fn c(rgb: (u8, u8, u8)) -> Color32 {
        Color32::from_rgb(rgb.0, rgb.1, rgb.2)
    }

    /// Dibuja la mascota dentro de `rect`. `tiempo` en segundos para animar:
    /// rebote al trabajar, balanceo al esperar, respiración en reposo,
    /// temblor en error y salto al terminar. Parpadea cada pocos segundos.
    pub fn dibujar(p: &Painter, rect: Rect, m: Mascota, estado: EstadoAgente, tiempo: f64) {
        let centro = rect.center();
        let radio = rect.width().min(rect.height()) * 0.34;
        let (dx, dy) = match estado {
            EstadoAgente::Trabajando => (0.0, (tiempo * 6.0).sin() as f32 * radio * 0.08),
            EstadoAgente::Esperando => ((tiempo * 2.2).sin() as f32 * radio * 0.07, 0.0),
            EstadoAgente::Error => ((tiempo * 30.0).sin() as f32 * radio * 0.03, 0.0),
            EstadoAgente::Reposo => (0.0, (tiempo * 1.4).sin() as f32 * radio * 0.04),
            EstadoAgente::Terminado => (0.0, -((tiempo * 5.0).sin().abs()) as f32 * radio * 0.16),
        };
        let c0 = Pos2::new(centro.x + dx, centro.y + dy);
        // Sombra suave.
        p.circle_filled(
            Pos2::new(centro.x, centro.y + radio * 1.18),
            radio * 0.72,
            Color32::from_rgba_unmultiplied(0, 0, 0, 70),
        );
        // Orejas / cuernos / antena según mascota.
        match m.clave {
            "gato-pixel" | "zorro-neon" => {
                for signo in [-1.0f32, 1.0] {
                    let base = Pos2::new(c0.x + signo * radio * 0.62, c0.y - radio * 0.62);
                    p.add(eframe::egui::Shape::convex_polygon(
                        vec![
                            base,
                            Pos2::new(base.x + signo * radio * 0.34, base.y - radio * 0.52),
                            Pos2::new(base.x + signo * radio * 0.52, base.y + radio * 0.18),
                        ],
                        c(m.color),
                        Stroke::NONE,
                    ));
                }
            }
            "dragon-mini" => {
                for signo in [-1.0f32, 1.0] {
                    let base = Pos2::new(c0.x + signo * radio * 0.45, c0.y - radio * 0.8);
                    p.add(eframe::egui::Shape::convex_polygon(
                        vec![
                            base,
                            Pos2::new(base.x + signo * radio * 0.16, base.y - radio * 0.42),
                            Pos2::new(base.x + signo * radio * 0.4, base.y + radio * 0.05),
                        ],
                        c(m.acento),
                        Stroke::NONE,
                    ));
                }
            }
            "robotito-vector" => {
                p.line_segment(
                    [Pos2::new(c0.x, c0.y - radio), Pos2::new(c0.x, c0.y - radio * 1.34)],
                    Stroke::new(3.0_f32, c(m.acento)),
                );
                p.circle_filled(Pos2::new(c0.x, c0.y - radio * 1.42), radio * 0.13, c(m.acento));
            }
            _ => {}
        }
        // Cuerpo.
        if m.clave == "robotito-vector" {
            p.rect_filled(
                Rect::from_center_size(c0, Vec2::new(radio * 1.9, radio * 1.7)),
                Rounding::same(radio * 0.42),
                c(m.color),
            );
            p.rect_filled(
                Rect::from_center_size(
                    Pos2::new(c0.x, c0.y + radio * 0.05),
                    Vec2::new(radio * 1.45, radio * 1.1),
                ),
                Rounding::same(radio * 0.3),
                Color32::from_rgb(15, 23, 42),
            );
        } else if m.clave == "fantasma-byte" {
            p.circle_filled(Pos2::new(c0.x, c0.y - radio * 0.18), radio * 0.92, c(m.color));
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(c0.x - radio * 0.92, c0.y - radio * 0.2),
                    Pos2::new(c0.x + radio * 0.92, c0.y + radio * 0.78),
                ),
                Rounding::ZERO,
                c(m.color),
            );
            for i in 0..4 {
                let x = c0.x - radio * 0.69 + i as f32 * radio * 0.46;
                p.circle_filled(Pos2::new(x, c0.y + radio * 0.78), radio * 0.23, c(m.color));
            }
        } else {
            p.circle_filled(c0, radio, c(m.color));
            // Hocico / barriga clara.
            p.circle_filled(
                Pos2::new(c0.x, c0.y + radio * 0.42),
                radio * 0.46,
                Color32::from_rgba_unmultiplied(255, 255, 255, 190),
            );
        }
        // Ojos con parpadeo y expresión por estado.
        let parpadeo = (tiempo % 3.7) > 3.55;
        let ojo_y = c0.y - radio * 0.12;
        let ojo_dx = radio * 0.36;
        let color_ojo = if m.clave == "robotito-vector" { c(m.acento) } else { Color32::from_rgb(30, 27, 40) };
        for signo in [-1.0f32, 1.0] {
            let ojo = Pos2::new(c0.x + signo * ojo_dx, ojo_y);
            match estado {
                EstadoAgente::Reposo => {
                    p.line_segment(
                        [Pos2::new(ojo.x - radio * 0.13, ojo.y), Pos2::new(ojo.x + radio * 0.13, ojo.y)],
                        Stroke::new(3.0_f32, color_ojo),
                    );
                }
                EstadoAgente::Error => {
                    let r = radio * 0.12;
                    p.line_segment([Pos2::new(ojo.x - r, ojo.y - r), Pos2::new(ojo.x + r, ojo.y + r)], Stroke::new(3.0_f32, Color32::from_rgb(220, 38, 38)));
                    p.line_segment([Pos2::new(ojo.x - r, ojo.y + r), Pos2::new(ojo.x + r, ojo.y - r)], Stroke::new(3.0_f32, Color32::from_rgb(220, 38, 38)));
                }
                _ if parpadeo => {
                    p.line_segment(
                        [Pos2::new(ojo.x - radio * 0.12, ojo.y), Pos2::new(ojo.x + radio * 0.12, ojo.y)],
                        Stroke::new(3.0_f32, color_ojo),
                    );
                }
                _ => {
                    p.circle_filled(ojo, radio * 0.13, color_ojo);
                    p.circle_filled(Pos2::new(ojo.x + radio * 0.04, ojo.y - radio * 0.04), radio * 0.045, Color32::WHITE);
                }
            }
        }
        // Boca.
        let boca = Pos2::new(c0.x, c0.y + radio * 0.34);
        match estado {
            EstadoAgente::Terminado | EstadoAgente::Trabajando => {
                p.add(eframe::egui::Shape::convex_polygon(
                    vec![
                        Pos2::new(boca.x - radio * 0.2, boca.y),
                        Pos2::new(boca.x + radio * 0.2, boca.y),
                        Pos2::new(boca.x, boca.y + radio * 0.22),
                    ],
                    Color32::from_rgb(190, 60, 80),
                    Stroke::NONE,
                ));
            }
            EstadoAgente::Error => {
                p.line_segment(
                    [Pos2::new(boca.x - radio * 0.16, boca.y + radio * 0.08), Pos2::new(boca.x + radio * 0.16, boca.y - radio * 0.04)],
                    Stroke::new(3.0_f32, Color32::from_rgb(120, 40, 40)),
                );
            }
            EstadoAgente::Esperando => {
                p.circle_stroke(boca, radio * 0.1, Stroke::new(3.0_f32, Color32::from_rgb(90, 70, 60)));
            }
            EstadoAgente::Reposo => {
                p.line_segment(
                    [Pos2::new(boca.x - radio * 0.1, boca.y), Pos2::new(boca.x + radio * 0.1, boca.y)],
                    Stroke::new(3.0_f32, Color32::from_rgb(90, 70, 60)),
                );
            }
        }
        // Símbolo de estado flotante.
        let simbolo = match estado {
            EstadoAgente::Trabajando => "⚙",
            EstadoAgente::Esperando => "?",
            EstadoAgente::Error => "!",
            EstadoAgente::Reposo => "Z",
            EstadoAgente::Terminado => "✓",
        };
        let flot = (tiempo * 2.4).sin() as f32 * radio * 0.07;
        p.circle_filled(
            Pos2::new(c0.x + radio * 0.95, c0.y - radio * 0.95 + flot),
            radio * 0.3,
            c(m.acento),
        );
        p.text(
            Pos2::new(c0.x + radio * 0.95, c0.y - radio * 0.95 + flot),
            Align2::CENTER_CENTER,
            simbolo,
            FontId::proportional(radio * 0.42),
            Color32::from_rgb(15, 23, 42),
        );
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn catalogo_con_varias_mascotas() {
        assert!(MASCOTAS.len() >= 6);
        let mut claves: Vec<&str> = MASCOTAS.iter().map(|m| m.clave).collect();
        claves.sort_unstable();
        claves.dedup();
        assert_eq!(claves.len(), MASCOTAS.len());
        assert_eq!(buscar("no-existe").clave, "sirvienta-azul");
        assert_eq!(buscar("zorro-neon").nombre_es, "Zorro Neón");
    }

    #[test]
    fn sprites_chibi_con_cinco_estados() {
        use crate::modelo::EstadoAgente::*;
        let sprites: Vec<_> = MASCOTAS.iter().filter(|m| m.sprite).collect();
        assert_eq!(sprites.len(), 16);
        for m in sprites {
            for estado in [Reposo, Trabajando, Esperando, Error, Terminado] {
                let png = sprite_png(m.clave, estado).expect("frame sprite");
                assert!(png.len() > 10_000);
                assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            }
        }
        assert!(sprite_png("gato-pixel", Reposo).is_none());
    }

    #[test]
    fn caras_con_seis_expresiones() {
        use crate::modelo::EstadoAgente::*;
        let sprites: Vec<_> = MASCOTAS.iter().filter(|m| m.sprite).collect();
        assert_eq!(sprites.len(), 16);
        assert_eq!(EXPRESIONES.len(), 6);
        for m in sprites {
            for expresion in EXPRESIONES {
                let png = cara_png(m.clave, *expresion).expect("cara sprite");
                assert!(png.len() > 5_000, "{} {}", m.clave, expresion.clave());
                assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            }
        }
        assert!(cara_png("gato-pixel", Expresion::Feliz).is_none());
        // La cara sigue al estado del agente y el clic rota expresiones.
        assert_eq!(Expresion::desde_estado(Trabajando), Expresion::Concentrada);
        assert_eq!(Expresion::desde_estado(Esperando), Expresion::Sorprendida);
        assert_eq!(Expresion::desde_estado(Error), Expresion::Enfadada);
        assert_eq!(Expresion::desde_estado(Reposo), Expresion::Dormida);
        assert_eq!(Expresion::desde_estado(Terminado), Expresion::Feliz);
        assert_eq!(Expresion::Feliz.siguiente(), Expresion::Guino);
        assert_eq!(Expresion::Concentrada.siguiente(), Expresion::Feliz);
    }
}
