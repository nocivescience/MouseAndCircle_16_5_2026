use macroquad::prelude::*;
fn ventana_config()-> Conf {
    Conf { window_title: "Moviendo es circulo".to_string(), window_width: 800, window_height: 600, ..Default::default() }
}

#[macroquad::main(ventana_config)]
async fn main() {
    let mut circulo_x: f32 = 400.0;
    let mut circulo_y: f32 = 300.0;
    loop{
        clear_background( BLACK);
        if is_mouse_button_pressed(MouseButton::Left){
            let (mouse_x, mouse_y) = mouse_position();
            circulo_x = mouse_x;
            circulo_y = mouse_y;
        }
        draw_circle(circulo_x, circulo_y, 40.0,GREEN);
        draw_text("HExigear click izquierdo en cualquier parte de la ventana", 20.0, 30.0, 20.0, WHITE);
        draw_text(&format!("Posicion del circulo -> X: {:.1}, Y: {:.1}", circulo_x, circulo_y), 20.0, 55.0, 20.0, GRAY);
        next_frame().await;
    }
}