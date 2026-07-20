mod framebuffer;
mod line;
mod bmp;
mod png;
mod polygon;

use crate::framebuffer::Framebuffer;
use crate::bmp::WriteBmp;
use crate::png::WritePng;
use crate::polygon::Polygon;

fn main() {
    let mut framebuffer = Framebuffer::new(800, 600);

    framebuffer.set_background_color(0x333355);
    framebuffer.clear();

    // --- Datos de los polígonos (coordenadas del enunciado) ---
    let poly1: [(i32, i32); 10] = [
        (165, 380), (185, 360), (180, 330), (207, 345), (233, 330),
        (230, 360), (250, 380), (220, 385), (205, 410), (193, 383),
    ];

    let poly2: [(i32, i32); 4] = [
        (321, 335), (288, 286), (339, 251), (374, 302),
    ];

    let poly3: [(i32, i32); 3] = [
        (377, 249), (411, 197), (436, 249),
    ];

    let poly4: [(i32, i32); 18] = [
        (413, 177), (448, 159), (502, 88), (553, 53), (535, 36),
        (676, 37), (660, 52), (750, 145), (761, 179), (672, 192),
        (659, 214), (615, 214), (632, 230), (580, 230), (597, 215),
        (552, 214), (517, 144), (466, 180),
    ];

    // Polígono 5: agujero dentro del polígono 4 (no debe pintarse).
    let poly5: [(i32, i32); 4] = [
        (682, 175), (708, 120), (735, 148), (739, 170),
    ];

    // --- Colores (relleno y línea de cada polígono) ---
    let p1_fill = 0xFFD93D; // amarillo
    let p1_line = 0xFFFFFF;

    let p2_fill = 0x4D96FF; // azul
    let p2_line = 0xFFFFFF;

    let p3_fill = 0xFF6B6B; // rojo
    let p3_line = 0xFFFFFF;

    let p4_fill = 0x6BCB77; // verde
    let p4_line = 0xFFFFFF;

    // --- Relleno ---
    // Los polígonos simples se rellenan pasando un solo contorno.
    framebuffer.fill_polygon(&[&poly1], p1_fill);
    framebuffer.fill_polygon(&[&poly2], p2_fill);
    framebuffer.fill_polygon(&[&poly3], p3_fill);

    // El polígono 4 se rellena junto con el polígono 5 como contornos: la
    // regla par-impar deja el agujero (poly5) sin pintar.
    framebuffer.fill_polygon(&[&poly4, &poly5], p4_fill);

    // --- Contornos (líneas) sobre el relleno ---
    framebuffer.draw_polygon(&poly1, p1_line);
    framebuffer.draw_polygon(&poly2, p2_line);
    framebuffer.draw_polygon(&poly3, p3_line);
    framebuffer.draw_polygon(&poly4, p4_line);
    framebuffer.draw_polygon(&poly5, p4_line); // borde del agujero

    // --- Salida ---
    framebuffer
        .render_buffer("out.bmp")
        .expect("no se pudo escribir out.bmp");
    framebuffer
        .render_png("out.png")
        .expect("no se pudo escribir out.png");

    println!("Renderizado a out.bmp y out.png");
}
