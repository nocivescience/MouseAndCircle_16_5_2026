use macroquad::prelude::*;
fn ventana_config() ->Conf {
    Conf {
        window_title: "Moviendo el circulo".to_string(),
        window_width: 800,
        window_height: 600,
        window_resizable: false,
        ..Default::default()
    }
}
#[macroquad::main(ventana_config)]
async fn main() {
    let mut circulo_x = 400.0;
    let mut circulo_y = 300.0;

    let mut radio_size=  10.0;
    let mut circulo_color = YELLOW;
    loop {
        clear_background(BLACK);
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mouse_x, mouse_y) = mouse_position();
            circulo_x = mouse_x;
            circulo_y = mouse_y;
            radio_size = rand::gen_range(5.0, 30.0);
            circulo_color = Color::new(
                rand::gen_range(0.0, 1.0),
                rand::gen_range(0.0, 1.0),
                rand::gen_range(0.0, 1.0),
                1.0,
            );
        }
        draw_circle(circulo_x, circulo_y, radio_size, circulo_color);
        draw_text("Cálculo de lascoordenadas", 10.0,16.0,20.0, WHITE);
        draw_text(&format!("Posición relativa: {:.1} : {:.1}", circulo_x, circulo_y), 10.0, 40.0, 16.0, GRAY);
        draw_text(&format!(
            "Radio: {:.2}", radio_size
        ), 10.0, 65.0, 20.0, WHITE);
        draw_text(&format!("Color RGB: R{:.2}, G{:.2}, B{:.2}", circulo_color.r, circulo_color.g, circulo_color.b),10.0,90.0, 20.0, WHITE);
        next_frame().await;
    }
}