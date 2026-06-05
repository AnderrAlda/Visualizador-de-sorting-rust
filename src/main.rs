use macroquad::prelude::*;

#[macroquad::main("Sorting Visualizer window")] //este es el nombre de la ventana
async fn main() {
    loop {
        clear_background(Color::from_rgba(20, 20, 30, 255));

                // Rectángulo (x, y, ancho, alto, color)
        draw_rectangle(10.0, 10.0, 50.0, 50.0, RED);

        // Texto (texto, x, y, tamaño_fuente, color)
        draw_text("Hola", 100.0, 40.0, 30.0, WHITE);

        // Línea (x1, y1, x2, y2, grosor, color)
        draw_line(200.0, 100.0, 200.0, 300.0, 2.0, GREEN);

        // Dimensiones de la ventana
        let _ancho = screen_width();    // f32
        let _alto = screen_height();    // f32


        next_frame().await;
    }
}