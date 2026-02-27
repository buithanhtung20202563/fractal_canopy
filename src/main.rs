use raylib::prelude::*;
use std::f32::consts::PI;

const WIDTH: i32 = 600;
const HEIGHT: i32 = 600;
fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH, HEIGHT)
        .title("FRACTAN-CANOPY")
        .build();
    rl.set_target_fps(60);
    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::BLACK);
        draw_canopy_symetric(&mut d, Vector2::new((WIDTH / 2) as f32, (HEIGHT-20) as f32), 160.0, 0.0, 20.0);
    }
}


fn draw_canopy_symetric(d:&mut RaylibDrawHandle<'_>, vec:Vector2, lenght: f32, angle: f32, thickness: f32) {
    let x_end = vec.x + lenght*(angle*PI/180.0).sin();
    let y_end = vec.y - lenght*(angle*PI/180.0).cos();
    d.draw_line_ex(vec, Vector2::new(x_end, y_end), thickness, Color::YELLOWGREEN);
    if lenght < 1.0 {
        return;
    }
    draw_canopy_symetric(d, Vector2::new(x_end, y_end), lenght*0.7, angle+20.0, thickness*0.7);
    draw_canopy_symetric(d, Vector2::new(x_end, y_end), lenght*0.7, angle-20.0, thickness*0.7);

}

