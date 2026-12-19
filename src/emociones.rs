//! Emociones y vida de los personajes: expresiones extra con símbolos
//! flotantes, frases cortas en español, cariño al mantener pulsado,
//! parpadeo, respiración y sonidos suaves opcionales.

use crate::i18n::Idioma;
use crate::mascotas::Expresion;
use crate::modelo::EstadoAgente;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emocion {
    Feliz,
    Enamorada,
    Orgullosa,
    Curiosa,
    Concentrada,
    Sorprendida,
    Dormida,
    Enfadada,
    Carino,
    Celebrando,
}

pub const EMOCIONES: &[Emocion] = &[
    Emocion::Feliz,
    Emocion::Enamorada,
    Emocion::Orgullosa,
    Emocion::Curiosa,
    Emocion::Concentrada,
    Emocion::Sorprendida,
    Emocion::Dormida,
    Emocion::Enfadada,
    Emocion::Carino,
    Emocion::Celebrando,
];

impl Emocion {
    pub fn clave(&self) -> &'static str {
        match self {
            Self::Feliz => "feliz",
            Self::Enamorada => "enamorada",
            Self::Orgullosa => "orgullosa",
            Self::Curiosa => "curiosa",
            Self::Concentrada => "concentrada",
            Self::Sorprendida => "sorprendida",
            Self::Dormida => "dormida",
            Self::Enfadada => "enfadada",
            Self::Carino => "carino",
            Self::Celebrando => "celebrando",
        }
    }
    pub fn nombre_es(&self) -> &'static str {
        match self {
            Self::Feliz => "Feliz",
            Self::Enamorada => "Enamorada",
            Self::Orgullosa => "Orgullosa",
            Self::Curiosa => "Curiosa",
            Self::Concentrada => "Concentrada",
            Self::Sorprendida => "Sorprendida",
            Self::Dormida => "Dormida",
            Self::Enfadada => "Enfadada",
            Self::Carino => "Cariño",
            Self::Celebrando => "Celebrando",
        }
    }
    /// Cara sprite que mejor encaja con la emoción.
    pub fn expresion(&self) -> Expresion {
        match self {
            Self::Feliz | Self::Enamorada | Self::Carino | Self::Celebrando => Expresion::Feliz,
            Self::Orgullosa => Expresion::Guino,
            Self::Curiosa | Self::Sorprendida => Expresion::Sorprendida,
            Self::Concentrada => Expresion::Concentrada,
            Self::Dormida => Expresion::Dormida,
            Self::Enfadada => Expresion::Enfadada,
        }
    }
    pub fn simbolo(&self) -> &'static str {
        match self {
            Self::Feliz => "✿",
            Self::Enamorada | Self::Carino => "♥",
            Self::Orgullosa | Self::Celebrando => "★",
            Self::Curiosa | Self::Sorprendida => "?",
            Self::Concentrada => "⚙",
            Self::Dormida => "Z",
            Self::Enfadada => "💢",
        }
    }
    pub fn color_rgb(&self) -> (u8, u8, u8) {
        match self {
            Self::Enamorada | Self::Carino => (244, 114, 182),
            Self::Orgullosa | Self::Celebrando => (250, 204, 21),
            Self::Curiosa | Self::Sorprendida => (96, 165, 250),
            Self::Concentrada => (45, 212, 191),
            Self::Dormida => (148, 163, 184),
            Self::Enfadada => (248, 113, 113),
            Self::Feliz => (74, 222, 128),
        }
    }
    pub fn desde_estado(estado: EstadoAgente) -> Self {
        match estado {
            EstadoAgente::Trabajando => Self::Concentrada,
            EstadoAgente::Esperando => Self::Curiosa,
            EstadoAgente::Error => Self::Enfadada,
            EstadoAgente::Reposo => Self::Dormida,
            EstadoAgente::Terminado => Self::Celebrando,
        }
    }
    pub fn siguiente(&self) -> Self {
        let i = EMOCIONES.iter().position(|e| e == self).unwrap_or(0);
        EMOCIONES[(i + 1) % EMOCIONES.len()]
    }
    pub fn nombre(&self, idioma: Idioma) -> &'static str {
        match idioma {
            Idioma::Es => self.nombre_es(),
            Idioma::En => match self {
                Self::Feliz => "Happy", Self::Enamorada => "In love", Self::Orgullosa => "Proud",
                Self::Curiosa => "Curious", Self::Concentrada => "Focused", Self::Sorprendida => "Surprised",
                Self::Dormida => "Sleepy", Self::Enfadada => "Angry", Self::Carino => "Affection",
                Self::Celebrando => "Celebrating",
            },
            Idioma::Zh => match self {
                Self::Feliz => "开心", Self::Enamorada => "心动", Self::Orgullosa => "自豪",
                Self::Curiosa => "好奇", Self::Concentrada => "专注", Self::Sorprendida => "惊讶",
                Self::Dormida => "困倦", Self::Enfadada => "生气", Self::Carino => "亲昵",
                Self::Celebrando => "庆祝",
            },
        }
    }
    pub fn frase_idioma(&self, idioma: Idioma, semilla: usize) -> &'static str {
        if idioma == Idioma::Es { return self.frase(semilla); }
        let frases: &[&str] = match (idioma, self) {
            (Idioma::En, Self::Feliz) => &["What a lovely day!", "I am happy with you.", "Keep it up!"],
            (Idioma::En, Self::Enamorada) => &["♥ I love being here.", "You are my favourite person.", "♥ How lovely!"],
            (Idioma::En, Self::Orgullosa) => &["We did great!", "Look how well it is going.", "★ Proud of you!"],
            (Idioma::En, Self::Curiosa) => &["What is it doing?", "It needs your answer.", "Shall we continue?"],
            (Idioma::En, Self::Concentrada) => &["Working hard…", "Focused, do not disturb.", "Almost there."],
            (Idioma::En, Self::Sorprendida) => &["Oh! What was that?", "I did not expect that!", "What happened?"],
            (Idioma::En, Self::Dormida) => &["Zzz… resting.", "Resting, call me.", "Five more minutes…"],
            (Idioma::En, Self::Enfadada) => &["Something failed.", "Let us check the error.", "No worries, we will fix it."],
            (Idioma::En, Self::Carino) => &["♥ Mmm, so affectionate.", "♥ Just like that.", "♥ Thanks for the pets."],
            (Idioma::En, Self::Celebrando) => &["Finished! ★", "Well done!", "Time to celebrate!"],
            (Idioma::Zh, Self::Feliz) => &["多美好的一天！", "和你在一起很开心。", "继续加油！"],
            (Idioma::Zh, Self::Enamorada) => &["♥ 我喜欢在这里。", "你是我最喜欢的人。", "♥ 真美好！"],
            (Idioma::Zh, Self::Orgullosa) => &["我们做得太棒了！", "看，一切都很顺利。", "★ 为你自豪！"],
            (Idioma::Zh, Self::Curiosa) => &["它在做什么？", "它需要你的回复。", "我们继续吗？"],
            (Idioma::Zh, Self::Concentrada) => &["努力工作中…", "专注中，请勿打扰。", "快好了。"],
            (Idioma::Zh, Self::Sorprendida) => &["哦！那是什么？", "没想到会这样！", "发生什么了？"],
            (Idioma::Zh, Self::Dormida) => &["Zzz…休息中。", "休息中，叫我吧。", "再睡五分钟…"],
            (Idioma::Zh, Self::Enfadada) => &["出了点问题。", "我们检查一下错误。", "没关系，我们来修复。"],
            (Idioma::Zh, Self::Carino) => &["♥ 嗯，好亲昵。", "♥ 就这样。", "♥ 谢谢你的抚摸。"],
            (Idioma::Zh, Self::Celebrando) => &["完成了！★", "做得好！", "庆祝一下！"],
            _ => &[""],
        };
        frases[semilla % frases.len()]
    }
    pub fn frase(&self, semilla: usize) -> &'static str {
        let frases: &[&str] = match self {
            Self::Feliz => &["¡Qué buen día!", "Estoy contenta contigo.", "¡A seguir así!"],
            Self::Enamorada => &["♥ Me encanta estar aquí.", "Eres mi persona favorita.", "♥ ¡Qué bonito!"],
            Self::Orgullosa => &["¡Lo hemos hecho genial!", "Mira qué bien va todo.", "★ ¡Orgullosa de ti!"],
            Self::Curiosa => &["¿Qué estará haciendo?", "Necesita tu respuesta.", "¿Seguimos?"],
            Self::Concentrada => &["Trabajando a tope…", "Concentrada, no molestar.", "Ya casi está."],
            Self::Sorprendida => &["¡Oh! ¿Y eso?", "¡No me lo esperaba!", "¿Qué ha pasado?"],
            Self::Dormida => &["Zzz… descansando.", "En reposo, avísame.", "Cinco minutitos más…"],
            Self::Enfadada => &["Algo ha fallado.", "Uf, revisemos el error.", "No pasa nada, lo arreglamos."],
            Self::Carino => &["♥ Mmm, qué cariño.", "♥ Así me gusta.", "♥ Gracias por las caricias."],
            Self::Celebrando => &["¡Terminado! ★", "¡Bien hecho!", "¡A celebrarlo!"],
        };
        frases[semilla % frases.len()]
    }
    /// Nota suave asociada (Hz), para el sonido opcional.
    pub fn nota_hz(&self) -> f32 {
        match self {
            Self::Enamorada | Self::Carino => 880.0,
            Self::Celebrando | Self::Orgullosa => 1046.5,
            Self::Curiosa | Self::Sorprendida => 987.8,
            Self::Enfadada => 392.0,
            Self::Dormida => 523.3,
            _ => 783.99,
        }
    }
}

/// Parpadeo breve cada pocos segundos.
pub fn parpadeando(tiempo: f64) -> bool {
    (tiempo % 3.8) < 0.12
}

/// Respiración suave: escala cercana a 1.
pub fn respiracion(tiempo: f64) -> f32 {
    1.0 + (tiempo * 1.6).sin() as f32 * 0.015
}

/// WAV mono de 16 bits con una nota suave que se apaga, generado en
/// código: sin ficheros ni dependencias de audio.
pub fn wav_nota(hz: f32, segundos: f32) -> Vec<u8> {
    let frecuencia = 22_050u32;
    let muestras = (frecuencia as f32 * segundos) as usize;
    let mut datos = Vec::with_capacity(44 + muestras * 2);
    let bytes_datos = (muestras * 2) as u32;
    datos.extend_from_slice(b"RIFF");
    datos.extend_from_slice(&(36 + bytes_datos).to_le_bytes());
    datos.extend_from_slice(b"WAVEfmt ");
    datos.extend_from_slice(&16u32.to_le_bytes());
    datos.extend_from_slice(&1u16.to_le_bytes()); // PCM
    datos.extend_from_slice(&1u16.to_le_bytes()); // mono
    datos.extend_from_slice(&frecuencia.to_le_bytes());
    datos.extend_from_slice(&(frecuencia * 2).to_le_bytes());
    datos.extend_from_slice(&2u16.to_le_bytes());
    datos.extend_from_slice(&16u16.to_le_bytes());
    datos.extend_from_slice(b"data");
    datos.extend_from_slice(&bytes_datos.to_le_bytes());
    for i in 0..muestras {
        let t = i as f32 / frecuencia as f32;
        let envolvente = (1.0 - t / segundos).max(0.0).powi(2);
        let muestra = (2.0 * std::f32::consts::PI * hz * t).sin() * envolvente * 0.25;
        datos.extend_from_slice(&((muestra * i16::MAX as f32) as i16).to_le_bytes());
    }
    datos
}

/// Reproduce la nota si hay reproductor del sistema (paplay/aplay).
/// Solo se llama si el usuario activó los sonidos en ajustes.
pub fn sonar(emocion: Emocion) {
    let ruta = std::env::temp_dir().join(format!("mascota-ia-{}.wav", emocion.clave()));
    if std::fs::write(&ruta, wav_nota(emocion.nota_hz(), 0.35)).is_err() {
        return;
    }
    for reproductor in ["paplay", "aplay"] {
        if std::process::Command::new(reproductor)
            .arg(&ruta)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .is_ok()
        {
            return;
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn diez_emociones_con_frase_y_simbolo() {
        assert_eq!(EMOCIONES.len(), 10);
        for e in EMOCIONES {
            assert!(!e.frase(0).is_empty());
            assert!(!e.simbolo().is_empty());
            assert!(!e.nombre_es().is_empty());
        }
        assert_eq!(Emocion::Carino.simbolo(), "♥");
        assert_eq!(Emocion::desde_estado(EstadoAgente::Terminado), Emocion::Celebrando);
        assert_eq!(Emocion::Feliz.siguiente(), Emocion::Enamorada);
        for idioma in [Idioma::Es, Idioma::En, Idioma::Zh] {
            assert!(!Emocion::Carino.nombre(idioma).is_empty());
            assert!(!Emocion::Carino.frase_idioma(idioma, 1).is_empty());
        }
    }

    #[test]
    fn parpadeo_y_respiracion() {
        assert!(parpadeando(0.05));
        assert!(!parpadeando(1.0));
        assert!((respiracion(0.0) - 1.0).abs() < 0.001);
        assert!(respiracion(1.0) > 0.98 && respiracion(1.0) < 1.02);
    }

    #[test]
    fn wav_valido() {
        let wav = wav_nota(880.0, 0.2);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert!(wav.len() > 44);
    }
}
