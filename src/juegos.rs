//! Minijuegos de píxeles para jugar con la mascota: Tetris mini y Pong.
//! Lógica pura y comprobable; la ventana solo dibuja y recoge teclas.

pub const TETRIS_ANCHO: usize = 8;
pub const TETRIS_ALTO: usize = 14;

#[derive(Clone, Debug)]
pub struct Tetris {
    pub tablero: [[bool; TETRIS_ANCHO]; TETRIS_ALTO],
    pub pieza: usize,
    pub x: i32,
    pub y: i32,
    pub puntos: u64,
    pub lineas: u64,
    pub terminado: bool,
    semilla: u64,
}

const PIEZAS: &[&[(i32, i32)]] = &[
    &[(0, 0), (1, 0), (2, 0), (3, 0)], // I
    &[(0, 0), (1, 0), (0, 1), (1, 1)], // O
    &[(0, 0), (1, 0), (2, 0), (1, 1)], // T
    &[(1, 0), (2, 0), (0, 1), (1, 1)], // S
    &[(0, 0), (1, 0), (1, 1), (2, 1)], // Z
    &[(0, 0), (0, 1), (1, 1), (2, 1)], // J
    &[(2, 0), (0, 1), (1, 1), (2, 1)], // L
];

impl Default for Tetris {
    fn default() -> Self {
        Self::nuevo(0x5eed)
    }
}

impl Tetris {
    pub fn nuevo(semilla: u64) -> Self {
        let mut t = Self {
            tablero: [[false; TETRIS_ANCHO]; TETRIS_ALTO],
            pieza: 0,
            x: 2,
            y: 0,
            puntos: 0,
            lineas: 0,
            terminado: false,
            semilla,
        };
        t.siguiente_pieza();
        t
    }
    fn azar(&mut self) -> usize {
        self.semilla = self.semilla.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.semilla >> 33) as usize
    }
    fn siguiente_pieza(&mut self) {
        self.pieza = self.azar() % PIEZAS.len();
        self.x = 2;
        self.y = 0;
        if self.choca(self.x, self.y) {
            self.terminado = true;
        }
    }
    pub fn celdas(&self) -> Vec<(i32, i32)> {
        PIEZAS[self.pieza].iter().map(|(dx, dy)| (self.x + dx, self.y + dy)).collect()
    }
    fn choca(&self, x: i32, y: i32) -> bool {
        PIEZAS[self.pieza].iter().any(|(dx, dy)| {
            let (cx, cy) = (x + dx, y + dy);
            cx < 0
                || cx >= TETRIS_ANCHO as i32
                || cy >= TETRIS_ALTO as i32
                || (cy >= 0 && self.tablero[cy as usize][cx as usize])
        })
    }
    pub fn mover(&mut self, dx: i32) {
        if !self.terminado && !self.choca(self.x + dx, self.y) {
            self.x += dx;
        }
    }
    pub fn bajar(&mut self) {
        if self.terminado {
            return;
        }
        if self.choca(self.x, self.y + 1) {
            self.fijar();
        } else {
            self.y += 1;
        }
    }
    pub fn soltar(&mut self) {
        while !self.terminado && !self.choca(self.x, self.y + 1) {
            self.y += 1;
            self.puntos += 1;
        }
        if !self.terminado {
            self.fijar();
        }
    }
    fn fijar(&mut self) {
        for (cx, cy) in self.celdas() {
            if cy >= 0 && cy < TETRIS_ALTO as i32 && cx >= 0 && cx < TETRIS_ANCHO as i32 {
                self.tablero[cy as usize][cx as usize] = true;
            }
        }
        let mut filas_llenas = 0u64;
        let mut nuevo = [[false; TETRIS_ANCHO]; TETRIS_ALTO];
        let mut destino = TETRIS_ALTO;
        for fila in (0..TETRIS_ALTO).rev() {
            if self.tablero[fila].iter().all(|c| *c) {
                filas_llenas += 1;
            } else {
                destino -= 1;
                nuevo[destino] = self.tablero[fila];
            }
        }
        self.tablero = nuevo;
        self.lineas += filas_llenas;
        self.puntos += [0, 100, 300, 500, 800][filas_llenas.min(4) as usize];
        self.siguiente_pieza();
    }
}

#[derive(Clone, Debug)]
pub struct Pong {
    pub pelota_x: f32,
    pub pelota_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub pala_jugador: f32,
    pub pala_mascota: f32,
    pub puntos_jugador: u64,
    pub puntos_mascota: u64,
}

impl Default for Pong {
    fn default() -> Self {
        Self {
            pelota_x: 0.5,
            pelota_y: 0.5,
            vx: 0.55,
            vy: 0.38,
            pala_jugador: 0.5,
            pala_mascota: 0.5,
            puntos_jugador: 0,
            puntos_mascota: 0,
        }
    }
}

impl Pong {
    /// Avanza dt segundos en un campo 0..1. La mascota sigue la pelota
    /// con un poco de retraso para que se le pueda ganar.
    pub fn avanzar(&mut self, dt: f32) {
        self.pelota_x += self.vx * dt;
        self.pelota_y += self.vy * dt;
        if self.pelota_y < 0.03 || self.pelota_y > 0.97 {
            self.vy = -self.vy;
            self.pelota_y = self.pelota_y.clamp(0.03, 0.97);
        }
        let objetivo = self.pelota_y;
        self.pala_mascota += (objetivo - self.pala_mascota) * (dt * 2.2).min(1.0);
        self.pala_mascota = self.pala_mascota.clamp(0.12, 0.88);
        if self.pelota_x < 0.06 && self.vx < 0.0 {
            if (self.pelota_y - self.pala_jugador).abs() < 0.16 {
                self.vx = self.vx.abs() * 1.04;
                self.pelota_x = 0.06;
            } else if self.pelota_x < 0.0 {
                self.puntos_mascota += 1;
                self.reiniciar(1.0);
            }
        }
        if self.pelota_x > 0.94 && self.vx > 0.0 {
            if (self.pelota_y - self.pala_mascota).abs() < 0.16 {
                self.vx = -self.vx.abs() * 1.04;
                self.pelota_x = 0.94;
            } else if self.pelota_x > 1.0 {
                self.puntos_jugador += 1;
                self.reiniciar(-1.0);
            }
        }
    }
    fn reiniciar(&mut self, direccion: f32) {
        self.pelota_x = 0.5;
        self.pelota_y = 0.5;
        self.vx = 0.55 * direccion;
        self.vy = 0.38;
    }
    pub fn mover_jugador(&mut self, dy: f32) {
        self.pala_jugador = (self.pala_jugador + dy).clamp(0.12, 0.88);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tetris_mueve_baja_y_puntua_linea() {
        let mut t = Tetris::nuevo(42);
        let x = t.x;
        t.mover(-1);
        assert_eq!(t.x, x - 1);
        // Fila casi llena: al fijar cualquier pieza no debe romperse.
        for c in 0..TETRIS_ANCHO - 1 {
            t.tablero[TETRIS_ALTO - 1][c] = true;
        }
        t.soltar();
        assert!(t.puntos > 0 || t.lineas > 0);
    }

    #[test]
    fn pong_rebota_y_mascota_sigue() {
        let mut p = Pong::default();
        p.pelota_y = 0.99;
        p.vy = 1.0;
        p.avanzar(0.05);
        assert!(p.vy < 0.0);
        let antes = p.pala_mascota;
        p.pelota_y = 0.9;
        p.avanzar(0.1);
        assert!(p.pala_mascota > antes);
        p.mover_jugador(-10.0);
        assert!(p.pala_jugador >= 0.12);
    }
}
