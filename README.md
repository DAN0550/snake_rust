# rust-snake

Two small Snake programs, from when I was learning Rust. They are hobby projects, not polished software.

| Folder | What it is | Originally written | Status |
|---|---|---|---|
| `snake_rust` | Snake you play yourself | 23-27 November 2025 | Works |
| `snake_astar` | Snake that plays itself | 17-28 December 2025 | Unfinished, it runs but doesn't win |

## Running them

You need [Rust](https://rustup.rs). Go into the folder you want and run it:

```bash
cd snake_rust
cargo run --release
```

On Linux you may need these packages first:

```bash
sudo apt install libxkbcommon-dev libwayland-cursor0 libwayland-dev
```

Tested on Linux with stable Rust 1.98.1.

## snake_rust

Turn with the arrow keys and quit with Esc.

Eat the red apples to grow. If you hit a wall or yourself, the window closes.

It's literally just snake.

## snake_astar

The snake finds its own way to each apple with A* pathfinding. If it can't reach the apple, it follows its own tail to buy time.

It is unfinished. Sooner or later it traps itself, and then it either crashes with an error or runs into something. In 200 test games it typically reached a length of about 50, and 102 at best.

The pathfinding is in `src/slow.rs`. `src/mo.rs` has a version that draws the search as it happens, but it is not switched on. `blorp.rs`, `glorp.rs` and `sim.rs` are unused leftovers.

I wrote this to unwind after work, so please excuse the silly names in the code.

## Changes since then

In December 2026 I renamed both projects, removed a build setting from `snake_rust` that needed nightly Rust, and removed one extra `}` that stopped `snake_astar` from compiling. The rest of the code is as I left it.
