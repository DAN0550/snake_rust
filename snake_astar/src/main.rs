#![windows_subsystem = "windows"]
mod snake;
mod blorp;
mod glorp;
mod slow;
mod sim;
mod mo;

use glam::{i16vec2, I16Vec2};
use minifb::{Key, Scale, ScaleMode, Window, WindowOptions};
use crate::mo::painv;
use crate::slow::pain;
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
    // window.set_target_fps(30);
    let mut elapsed_frames = 0;
    let mut game = Game::new((5, 5));
    let mut moves = vec![];
    // let mut l = game.body.len();
    // let mut stalling = false;
    let head = game.head;
    let mut head = i16vec2((head%WIDTH) as i16, (head/WIDTH) as i16);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        if moves.is_empty() {
            // println!("regen | stalling: {} | {l}, {}, {}", stalling, game.body.len(), moves.len());
            moves = pain(head, &game).unwrap();
            
            // moves = painv(head, &mut game, &mut window).unwrap();
            // l = game.body.len();
        }
        // else if stalling {
        //     (moves, stalling) = pain(head, &game.grid, tail).unwrap();
        // }
        let dir = moves.pop().unwrap();
        game.update_direction((dir.x as isize, dir.y as isize));
        if game.update() {
            head += dir
        } else {
            break
        }
        // for key in window.get_keys() {
        //     match key {
        //         Key::Up => dir = (0, -1),
        //         Key::Down => dir = (0, 1),
        //         Key::Left => dir = (-1, 0),
        //         Key::Right => dir = (1, 0),
        //         _ => { continue }
        //     }
        // }
        //
        // if elapsed_frames == 0 {
        //     if dir != (0, 0) {
        //         game.update_direction(dir);
        //     }
        //     if !game.update() { break }
        // }
        window
            .update_with_buffer(game.buffer.as_slice(), WIDTH, HEIGHT)
            .unwrap();
        elapsed_frames = (elapsed_frames + 1) % UPDATE_RATE;
    }
}
fn manh(a: (i8, i8), b: (i8, i8)) -> u8 {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}
fn hypot(a: (i8, i8), b: (i8, i8)) -> f32 {
    (a.0.abs_diff(b.0) as f32).hypot(a.1.abs_diff(b.1) as f32)
}