use crate::{HEIGHT, WIDTH};
use rand::seq::IndexedMutRandom;
use std::collections::VecDeque;

const IWIDTH: isize = WIDTH as isize;
pub(crate) const DWIDTH: usize = WIDTH * 2;
pub(crate) const SIZE: usize = HEIGHT * WIDTH;
// const GREEN: u32 = 0x008ecc39;
// const GREEN_ALT_OFFSET: u32 = 0x00a7d948 - GREEN;
pub(crate) const GREEN: u32 = 0x0062BC2F + 0x00111111;
pub(crate) const GREEN_ALT_OFFSET: u32 = 0x00C0FF6D - GREEN - 0x00111111;
const DARK_GREEN: u32 = 0x00136d15;
const RED: u32 = 0x00C7372F;
const BLUE: u32 = 0x000066CC;
const BLUE_ALT: u32 = 0x000080FF;
#[derive(Clone)]
pub struct Game {
    pub buffer: Vec<u32>,
    pub grid: [u8; SIZE],
    pub head: usize,
    pub body: VecDeque<usize>,
    pub direction: (isize, isize),
    free: Vec<usize>,
}
impl Game {
    pub fn new(snake_pos: (usize, usize)) -> Self {
        let head = snake_pos.0 + WIDTH * snake_pos.1;
        let tail = (snake_pos.0 - 1) + WIDTH * (snake_pos.1 - 1);
        let mut game = Game {
            buffer: vec![0; SIZE],
            grid: [0; SIZE],
            head,
            body: VecDeque::new(),
            direction: (1, 0),
            free: (0..SIZE).collect(),
        };
        game.body.push_back(tail);
        game.set_square(tail);
        game.buffer[tail] = BLUE;

        game.set_square(head);
        game.buffer[head] = BLUE_ALT;

        let h = HEIGHT - 1;
        let w = WIDTH - 1;
        for i in 0..SIZE {
            let x = i % WIDTH;
            let y = i / WIDTH;
            if x == 0 || x == w || y == 0 || y == h {
                game.set_square(i);
                game.buffer[i] = DARK_GREEN;
            } else {
                game.buffer[i] = GREEN + ((x+y/2) as u32 / 4 % 2) * GREEN_ALT_OFFSET
            }
        }
        game.add_apple();
        game
    }
    fn set_square(&mut self, i: usize) {
        self.grid[i] = 1;
        self.free.retain(|value| *value != i);
    }
    fn free_square(&mut self, i: usize) {
        self.grid[i] = 0;
        self.free.push(i);
        self.buffer[i] = GREEN + ((i % WIDTH + i / DWIDTH) as u32 / 4 % 2) * GREEN_ALT_OFFSET;
    }
    pub fn update_direction(&mut self, direction: (isize, isize)) {
        if self.direction.0 + direction.0 != 0 || self.direction.1 + direction.1 != 0 {
            self.direction = direction;
        }
    }
    pub fn update(&mut self) -> bool {
        let new_pos = self.head.saturating_add_signed(self.direction.0 + self.direction.1 * IWIDTH);

        match self.grid[new_pos] {
            0 => {
                self.move_snake(new_pos);
                let tail = self.body.pop_back().unwrap();
                self.free_square(tail);
                true
            }
            1 => {
                if self.body.len() != 0 && new_pos == self.body.pop_back().unwrap() {
                    self.move_snake(new_pos);
                    true
                } else { false }
            }
            _ => {
                self.move_snake(new_pos);
                self.add_apple()
            }
        }
    }
    fn move_snake(&mut self, new_pos: usize) {
        self.body.push_front(self.head);
        self.buffer[self.head] = BLUE;
        self.head = new_pos;
        self.set_square(new_pos);
        self.buffer[new_pos] = BLUE_ALT;
    }
    fn add_apple(&mut self) -> bool {
        if let Some(free_square) = self.free.choose_mut(&mut rand::rng()) {
            self.grid[*free_square] = 2;
            self.buffer[*free_square] = RED;
            true
        } else { false }
    }
}
