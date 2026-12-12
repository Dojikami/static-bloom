//! Render the guide's weapon sheet through the game's own drawing code.
use macroquad::prelude::*;
use static_bloom::{art, data::WEAPON_COUNT};

fn config() -> macroquad::conf::Conf {
    art::config(Conf {
        window_title: "Static Bloom • Guide artwork".into(),
        window_width: 4 * 216,
        window_height: WEAPON_COUNT.div_ceil(4) as i32 * 132,
        window_resizable: false,
        high_dpi: false,
        ..Default::default()
    })
}

#[macroquad::main(config)]
async fn main() {
    next_frame().await;
    clear_background(Color::from_rgba(13, 23, 40, 255));
    for k in 0..WEAPON_COUNT {
        let p = vec2(108. + (k % 4) as f32 * 216., 66. + (k / 4) as f32 * 132.);
        art::weapon(k, p, -0.45, 4.);
    }
    get_screen_data().export_png("docs/arms.png");
}
