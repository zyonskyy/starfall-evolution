mod audio;
mod background;
mod game;
mod render;
mod rng;
mod ui;

#[cfg(target_os = "android")]
mod android_glue;

use macroquad::prelude::*;

use game::Game;

fn window_conf() -> Conf {
    Conf {
        window_title: "STARFALL: EVOLUTION".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        fullscreen: false,
        sample_count: 2,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;
    loop {
        let dt = get_frame_time().min(0.05);
        game.update(dt);
        game.draw();
        next_frame().await;
    }
}
