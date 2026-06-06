use macroquad::prelude::*;

fn ventana_config() -> Conf {
    Conf {
        window_title: "Mover círculo con Clic en Rust".to_string(),
        window_width: 800,
        window_height: 600,
        ..Default::default()
    }
}

#[macroquad::main(ventana_config)]
async fn main() {
    // Variables para almacenar la posición actual del círculo.
    // Lo inicializamos en el centro de la ventana.
    let mut circulo_x = 400.0;
    let mut circulo_y = 300.0;

    loop {
        // 1. Limpiar la pantalla con fondo negro
        clear_background(BLACK);

        // 2. Escuchar el evento de clic
        // Usamos `is_mouse_button_pressed` porque solo nos importa el INSTANTE en que se hace clic
        if is_mouse_button_pressed(MouseButton::Left) {
            // Guardamos la posición actual del mouse en nuestras variables de posición del círculo
            let (mouse_x, mouse_y) = mouse_position();
            circulo_x = mouse_x;
            circulo_y = mouse_y;
        }

        // 3. Dibujar el círculo rojo en la posición guardada
        draw_circle(circulo_x, circulo_y, 40.0, YELLOW);

        // 4. Textos de instrucciones en la pantalla
        draw_text("HExigeaz clic izquierdo en cualquier parte de la ventana", 20.0, 30.0, 20.0, WHITE);
        draw_text(&format!("Posición del círculo -> X: {:.1}, Y: {:.1}", circulo_x, circulo_y), 20.0, 55.0, 20.0, GRAY);

        next_frame().await;
    }
}