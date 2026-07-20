use crate::framebuffer::Framebuffer;
use crate::line::Line;

/// Relleno y contorno de polígonos de N puntos.
///
/// El relleno usa el algoritmo de barrido de líneas (scanline fill) con la
/// regla par-impar (even-odd). Al aceptar varios contornos a la vez, los
/// agujeros se resuelven de forma natural: un contorno interno (el hueco)
/// invierte la paridad de la línea de barrido, de modo que la zona del agujero
/// queda fuera del relleno.
pub trait Polygon {
    /// Rellena la región definida por uno o más contornos con `color`.
    ///
    /// Para un polígono simple se pasa un solo contorno. Para un polígono con
    /// agujeros se pasan el contorno exterior y cada contorno interior; la
    /// regla par-impar deja los agujeros sin pintar.
    fn fill_polygon(&mut self, contours: &[&[(i32, i32)]], color: u32);

    /// Dibuja el contorno (línea) de un polígono cerrándolo automáticamente.
    fn draw_polygon(&mut self, points: &[(i32, i32)], color: u32);
}

impl Polygon for Framebuffer {
    fn fill_polygon(&mut self, contours: &[&[(i32, i32)]], color: u32) {
        // 1) Límites verticales de la figura (todas las aristas de todos los
        //    contornos) para recorrer solo las líneas de barrido necesarias.
        let mut y_min = i32::MAX;
        let mut y_max = i32::MIN;
        for contour in contours {
            for &(_, y) in *contour {
                y_min = y_min.min(y);
                y_max = y_max.max(y);
            }
        }
        if y_min > y_max {
            return; // no hay vértices
        }

        // Recortar al alto del framebuffer.
        y_min = y_min.max(0);
        y_max = y_max.min(self.height as i32 - 1);

        self.set_current_color(color);

        // 2) Para cada línea de barrido horizontal `y`...
        for y in y_min..=y_max {
            // 2a) Calcular las coordenadas X donde las aristas cruzan la línea.
            let mut crossings: Vec<i32> = Vec::new();

            for contour in contours {
                let n = contour.len();
                if n < 2 {
                    continue;
                }
                for i in 0..n {
                    let (x1, y1) = contour[i];
                    let (x2, y2) = contour[(i + 1) % n]; // arista i -> i+1 (cerrada)

                    // La arista cruza la línea `y` si un extremo está en/arriba
                    // y el otro estrictamente abajo. Esta condición asimétrica
                    // evita contar dos veces los vértices compartidos.
                    let crosses = (y1 <= y && y2 > y) || (y2 <= y && y1 > y);
                    if crosses {
                        // Intersección por interpolación lineal.
                        let t = (y - y1) as f32 / (y2 - y1) as f32;
                        let x = x1 as f32 + t * (x2 - x1) as f32;
                        crossings.push(x.round() as i32);
                    }
                }
            }

            // 2b) Ordenar los cruces y rellenar entre pares (regla par-impar).
            crossings.sort_unstable();

            let mut i = 0;
            while i + 1 < crossings.len() {
                let x_start = crossings[i].max(0);
                let x_end = crossings[i + 1].min(self.width as i32 - 1);
                for x in x_start..=x_end {
                    self.point(x as usize, y as usize);
                }
                i += 2; // saltar al siguiente par entrada/salida
            }
        }
    }

    fn draw_polygon(&mut self, points: &[(i32, i32)], color: u32) {
        let n = points.len();
        if n < 2 {
            return;
        }
        self.set_current_color(color);
        for i in 0..n {
            let (x1, y1) = points[i];
            let (x2, y2) = points[(i + 1) % n]; // cierra el último con el primero
            self.line(x1 as usize, y1 as usize, x2 as usize, y2 as usize);
        }
    }
}
