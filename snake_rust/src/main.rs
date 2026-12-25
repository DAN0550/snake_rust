#![windows_subsystem = "windows"]
mod snake;
use minifb::{Key, Scale, ScaleMode, Window, WindowOptions};
use crate::snake::Game;

const WIDTH: usize = 20;
const HEIGHT: usize = 20;
const UPDATE_RATE: usize = 5;

fn main() {
    let mut window = Window::new(
        "Snake! | Turn: Arrow Keys | Quit: Esc",
        WIDTH,
        HEIGHT,
        WindowOptions {
            borderless: false,
            title: true,
            resize: true,
            scale: Scale::X32,
            scale_mode: ScaleMode::Stretch,
            topmost: false,
            transparency: false,
            none: false,
        },
    )
        .unwrap_or_else(|e| {
            panic!("{}", e);
        });
    window.set_target_fps(30);
    let mut elapsed_frames = 0;
    let mut game = Game::new((5, 5));
    let mut dir = (0, 0);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        for key in window.get_keys() {
            match key {
                Key::Up => dir = (0, -1),
                Key::Down => dir = (0, 1),
                Key::Left => dir = (-1, 0),
                Key::Right => dir = (1, 0),
                _ => { continue }
            }
        }

        if elapsed_frames == 0 {
            if dir != (0, 0) {
                game.update_direction(dir);
            }
            if !game.update() { break }
        }
        window
            .update_with_buffer(game.buffer.as_slice(), WIDTH, HEIGHT)
            .unwrap();
        elapsed_frames = (elapsed_frames + 1) % UPDATE_RATE;
    }
}