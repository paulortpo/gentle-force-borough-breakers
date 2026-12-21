// Gentle Force: Borough Breakers — Rust + macroquad run & gun (web WASM + native desktop)
mod art;
mod audio;
mod bg;
mod bosses;
mod data;
mod font;
mod game;
mod gfx;
mod ui;
mod util;

#[cfg(test)]
mod tests;

use macroquad::prelude::*;

use crate::audio::AudioEngine;
use crate::data::{VIEW_H, VIEW_W};
use crate::game::{Game, SaveData};
use crate::util::View;

fn window_conf() -> Conf {
    Conf {
        window_title: "Gentle Force: Borough Breakers".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let save = SaveData::load();
    let mut audio = AudioEngine::new(save.muted).await;
    let mut game = Game::new(save);

    let mut rt = render_target(VIEW_W as u32, VIEW_H as u32);
    rt.texture.set_filter(FilterMode::Nearest);
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VIEW_W, VIEW_H));
    cam.render_target = Some(rt.clone());

    let mut fullscreen = false;

    loop {
        let dt = get_frame_time().min(0.05);
        let view = View::new();

        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }

        game.update(dt, &mut audio, &view);

        set_camera(&cam);
        clear_background(BLACK);
        game.draw();
        set_default_camera();

        clear_background(BLACK);
        let dw = VIEW_W * view.scale;
        let dh = VIEW_H * view.scale;
        draw_texture_ex(
            &rt.texture,
            view.dx,
            view.dy,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(dw, dh)), flip_y: true, ..Default::default() },
        );

        game.handle_pointer(&view, &mut audio);

        next_frame().await;
    }
}
