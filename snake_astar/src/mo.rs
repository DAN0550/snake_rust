use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::hash::Hash;
use either::Either;
use glam::{i16vec2, u16vec2, I16Vec2, U8Vec2};
use minifb::Key::B;
use minifb::Window;
use rayon::prelude::*;
use crate::{HEIGHT, WIDTH};
use crate::snake::{Game, GREEN, GREEN_ALT_OFFSET};
const BOUNDARY: I16Vec2 = i16vec2((WIDTH - 1) as i16, (HEIGHT - 1) as i16);
const DARK_GREEN: u32 = 0x00136d15;
const RED: u32 = 0x00C7372F;
const BLU: u32 = 0x004477DD;
const BLU_ALT: u32 = 0x0066A0FF;
#[derive(Debug, Clone, Copy)]
struct Tile {
    p: I16Vec2,
    g: u16,
    h: u16,
    f: u16,
    from: I16Vec2,
}
impl std::cmp::PartialEq for Tile {
    fn eq(&self, other: &Self) -> bool {
        self.p.cmpeq(other.p).all()
    }
}
impl Hash for Tile {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.p.hash(state);
    }
}
impl std::cmp::Eq for Tile {}

impl std::cmp::PartialOrd for Tile {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        other.f.partial_cmp(&self.f).or(other.h.partial_cmp(&self.h)).or(self.g.partial_cmp(&other.g))
    }
}

impl Ord for Tile {
    fn cmp(&self, other: &Tile) -> Ordering {
        other.f.cmp(&self.f).then(other.h.cmp(&self.h)).then(self.g.cmp(&other.g))
    }
}
impl Tile {
    fn new(p: I16Vec2, g: u16, t: I16Vec2, from: Option<I16Vec2>) -> Tile {
        let h = p.manhattan_distance(t) as u16;
        Tile {
            p,
            g,
            h,
            f: g + h,
            from: from.unwrap_or(p)
        }
    }
    fn opts(&self) -> [I16Vec2; 4] {
        [
            self.p + I16Vec2::X,
            self.p + I16Vec2::NEG_X,
            self.p + I16Vec2::Y,
            self.p + I16Vec2::NEG_Y,
        ]
    }
}
// fn apple_safe() -> bool {
//     todo
// }
// fn simulate_game() {
//
// }


// this should also consider the tail or less preferably run every move
// scratch that just gonna have it move blindly before I dig myself into another rabbit hole
fn try_stall_a(closed: HashMap<I16Vec2, (I16Vec2, u16)>) -> Option<Vec<I16Vec2>> {
    if let Some((worst, (parent, _))) = closed.iter().max_by_key(|(_, (_, d))| d ) {
        let mut path = vec![worst-parent];
        let mut current = *parent;
        loop {
            let n = closed.get(&current).unwrap().0;
            if n == current {
                break
            }
            path.push(current-n);
            current = n;
        }
        Some(path)
    } else { None }
}
fn try_stall(start: I16Vec2, end: I16Vec2, avoid: &HashSet<I16Vec2>) -> Option<Vec<I16Vec2>> {
    if let Some(n) = [
        start + I16Vec2::X,
        start + I16Vec2::NEG_X,
        start + I16Vec2::Y,
        start + I16Vec2::NEG_Y,
    ].iter()
        .filter(|p| !avoid.contains(p))
        .min_by_key(|p| p.manhattan_distance(end))
    {
        Some(vec![n-start])
    } else { None }
}

// fn t_star(start_p: I16Vec2, tail: I16Vec2, avoid_when: &Vec<I16Vec2>, avoid: &HashSet<I16Vec2>) -> Option<Vec<I16Vec2>> {
//     let mut open = BinaryHeap::<Tile>::new();
//     let mut open_set = HashSet::<I16Vec2>::new();
//     let start = Tile::new(start_p, 0, end, None);
//     open.push(start);
//     let mut closed = HashMap::new();
//     let mut f: Option<I16Vec2> = None;
//     let l = avoid_when.len();
//     while let Some(tile) = open.pop() {
//         let p = tile.p;
//         if p == end {
//             f = Some(tile.from);
//             break;
//         }
//         open_set.insert(p);
//         closed.insert(p, (tile.from, tile.g));
//         let new_g: u16 = tile.g + 1;
//         let e = l.saturating_sub(new_g as usize);
//         'neighbors: for new_p in tile.opts() {
//             // i wonder when its faster to hash instead of compare a bunch of data??
//             if avoid.contains(&new_p)
//                 || closed.contains_key(&new_p)
//                 || avoid_when[..e].contains(&new_p) {
//                 continue
//             }
//             if let Some((old_p, old_g)) = closed.get_mut(&new_p) {
//                 if new_g >= *old_g {
//                     continue
//                 }
//                 *old_p = new_p;
//                 *old_g = new_g;
//             }
//             if !open_set.contains(&new_p) {
//                 // if new_g as usize > l {
//                 //     let mut current = p;
//                 //     loop {
//                 //         let n = closed.get(&current).unwrap().0;
//                 //         if n == current {
//                 //             if n != start_p {
//                 //                 println!("im useful?");
//                 //                 continue 'neighbors;
//                 //             } else {
//                 //                 break
//                 //             }
//                 //         }
//                 //         current = n;
//                 //     }
//                 // }
//                 open_set.insert(p);
//                 open.push(Tile::new(new_p, new_g, end, Some(p)))
//             }
//         }
//     }
//     if let Some(parent) = f {
//         let mut path = vec![end-parent];
//         let mut current = parent;
//         loop {
//             let n = closed.get(&current).unwrap().0;
//             if n == current {
//                 return Some(path)
//             }
//             path.push(current-n);
//             current = n;
//         }
//     }
//     else {
//         None
//     }
//     // else {
//     //     try_stall_a(closed)
//     // }
// }

fn when_in_doubt(start_p: I16Vec2, avoid: &HashSet<I16Vec2>) -> Option<Vec<I16Vec2>> {
    let mut path = vec![];
    let mut current = start_p;
    let mut used = HashSet::new();
    let ops = |point: I16Vec2| {[
        point + I16Vec2::X,
        point + I16Vec2::Y,
        point + I16Vec2::NEG_Y,
        point + I16Vec2::NEG_X,
    ].into_iter().filter(|val| !avoid.contains(val)).collect()};
    'your_work: loop {
        used.insert(current);
        let mut opts: Vec<I16Vec2> = ops(current);
        if opts.is_empty() {
            break
        }
        let mut best = opts.pop().unwrap();
        let mut best_v = ops(best).len();
        if best_v == 2 {
            path.push(best);
            current = best;
            continue
        }
        for opt in opts {
            let n = ops(opt);
            let l = n.len();
            if l == best_v {continue}
            match l {
                2 => {
                    path.push(opt);
                    current = opt;
                    continue 'your_work;
                }
                3 => {
                    best_v = 3;
                    best = opt;
                }
                _ => { }
            }
        }
        path.push(best);
    }

    if path.is_empty() {
        None
    } else {
        let end = path.pop().unwrap();
        let parent = path.pop().unwrap();
        let mut body_once_told_me = vec![end - parent];
        let mut current = parent;
        while let Some(times_i_feel_like) = path.pop() {
            body_once_told_me.push(current - times_i_feel_like);
            current = times_i_feel_like;
        }
        Some(body_once_told_me)
    }
}
fn b_starv(start_p: I16Vec2, end: I16Vec2, avoid_when: &Vec<I16Vec2>, avoid: &HashSet<I16Vec2>, window: &mut Window, buf: &mut [u32]) -> Option<Vec<I16Vec2>> {
    let mut og = Vec::new();
    buf.clone_into(&mut og);
    let mut open = BinaryHeap::<Tile>::new();
    let mut open_set = HashSet::<I16Vec2>::new();
    let start = Tile::new(start_p, 0, end, None);
    open.push(start);
    let mut closed = HashMap::new();
    let mut f: Option<I16Vec2> = None;
    let l = avoid_when.len();
    while let Some(tile) = open.pop() {
        let p = tile.p;
        flippaflippa(window, buf, tile.from, BLU_ALT);
        flippaflippa(window, buf, p, BLU);
        if p == end {
            f = Some(tile.from);
            break;
        }
        open_set.insert(p);
        closed.insert(p, (tile.from, tile.g));
        let new_g: u16 = tile.g + 1;
        let e = l.saturating_sub(new_g as usize);
        for new_p in tile.opts() {
            if avoid.contains(&new_p)
                || closed.contains_key(&new_p)
                || avoid_when[..e].contains(&new_p) {
                continue
            }
            flippaflippa(window, buf, new_p, BLU);
            if let Some((old_p, old_g)) = closed.get_mut(&new_p) {
                if new_g >= *old_g {
                    continue
                }
                *old_p = new_p;
                *old_g = new_g;
            }
            if !open_set.contains(&new_p) {
                open_set.insert(p);
                open.push(Tile::new(new_p, new_g, end, Some(p)))
            }
            clears(window, buf, new_p);
        }
        // clears(window, buf, tile.from);
        // clears(window, buf, p);
    }
    if let Some(parent) = f {
        let mut path = vec![end-parent];
        let mut current = parent;

        flippaflippa(window, buf, current, BLU);
        loop {
            let n = closed.get(&current).unwrap().0;
            if n == current {
                buf.clone_from_slice(og.as_slice());
                return Some(path)
            }
            path.push(current-n);
            flippaflippa(window, buf, n, BLU);
            flippaflippa(window, buf, current, BLU_ALT);
            current = n;
        }
    }
    else {
        None
    }
    // else {
    //     try_stall_a(closed)
    // }
}
pub fn painv(start_p: I16Vec2, game: &mut Game, window: &mut Window) -> Option<Vec<I16Vec2>> {
    let tail = game.body.back().unwrap();
    let tail = i16vec2((tail%WIDTH) as i16, (tail/WIDTH) as i16);
    let mut avoid = HashSet::<I16Vec2>::new();
    let mut end = I16Vec2::ZERO;

    for (y, row) in game.grid.chunks_exact(WIDTH).enumerate() {
        let y = y as i16;
        for (x, v) in row.iter().enumerate() {
            match *v {
                0 => continue,
                1 => { avoid.insert(i16vec2(x as i16, y)); }
                2 => end = i16vec2(x as i16, y),
                _ => unreachable!()
            }
        }
    }
    avoid.remove(&start_p);
    avoid.remove(&tail);
    // if let Some(res) = a_star(start_p, end, &avoid) {
    //     return Some(res);
    // }
    let avoid_when =
        game.body.iter().map(|t| {
            i16vec2((t % WIDTH) as i16, (t / WIDTH) as i16)
        }).collect::<Vec<I16Vec2>>();
    // println!("b");
    if let Some(res) = a_starv(start_p, end, &avoid, window, &mut game.buffer) {
        return Some(res);
    }
    if let Some(res) = b_starv(start_p, tail, &avoid_when, &avoid, window, &mut game.buffer) {
        return Some(res);
    }
    // for v in avoid_when { avoid.insert(v); }
    // let me_buy_some_time = {
    //     a_star()
    //
    // }
    // when_in_doubt(start_p, &avoid)
    // try_stall(start_p, tail, &avoid)
    // None
    // for t in game.body.iter().rev() {
    //     let tail = i16vec2((t%WIDTH) as i16, (t/WIDTH) as i16);
    //     avoid.remove(&tail);
    //     if let Some(res) = a_star(start_p, tail, &avoid) {
    //         return Some(res);
    //     }
    // }
    // try_stall(start_p, end, &avoid)
    // try_stall(start_p, tail, &avoid)
    None

}
fn a_starv(start_p: I16Vec2, end: I16Vec2, avoid: &HashSet<I16Vec2>, window: &mut Window, buf: &mut [u32]) -> Option<Vec<I16Vec2>> {
    let mut og = Vec::new();
    buf.clone_into(&mut og);
    let mut open = BinaryHeap::<Tile>::new();
    let mut open_set = HashSet::<I16Vec2>::new();
    let start = Tile::new(start_p, 0, end, None);
    open.push(start);
    let mut closed = HashMap::new();
    let mut f: Option<I16Vec2> = None;
    while let Some(tile) = open.pop() {
        let p = tile.p;
        // flippaflippa(window, buf, tile.from, BLU_ALT);
        // flippaflippa(window, buf, p, BLU_ALT);
        if p == end {
            f = Some(tile.from);
            break;
        }
        open_set.insert(p);
        closed.insert(p, (tile.from, tile.g));
        let new_g = tile.g + 1;
        for new_p in tile.opts() {
            if avoid.contains(&new_p) || closed.contains_key(&new_p) {
                continue
            }
            flippaflippa(window, buf, new_p, BLU);
            if let Some((old_p, old_g)) = closed.get_mut(&new_p) {
                if new_g >= *old_g {
                    continue
                }
                *old_p = new_p;
                *old_g = new_g;
            }
            if !open_set.contains(&new_p) {
                open_set.insert(p);
                open.push(Tile::new(new_p, new_g, end, Some(p)))
            }
            clears(window, buf, new_p);
        }
        // clears(window, buf, p);
        // clears(window, buf, tile.from);
    }
    if !closed.is_empty() && let Some(parent) = f {
        let mut path = vec![end-parent];
        let mut current = parent;
        flippaflippa(window, buf, current, BLU_ALT);
        loop {
            let n = closed.get(&current).unwrap().0;
            if n == current {
                buf.clone_from_slice(og.as_slice());
                clears(window, buf, parent);
                return Some(path)
            }
            path.push(current-n);
            // flippaflippa(window, buf, n, BLU_ALT);
            // flippaflippa(window, buf, current, BLU);
            current = n;
        }
    }
    else { None }
    // else {
    //     try_stall_a(closed)
    // }
}
fn clears(w: &mut Window, buf: &mut [u32], i: I16Vec2) {
    let i = i.y as usize * WIDTH + i.x as usize;
    buf[i] = GREEN + ((i % WIDTH + i / crate::snake::DWIDTH) as u32 / 4 % 2) * GREEN_ALT_OFFSET;
    w.update_with_buffer(buf, WIDTH, HEIGHT).unwrap()
}
fn flippaflippa(w: &mut Window, buf: &mut [u32], i: I16Vec2, c: u32) {
    let i = i.y as usize * WIDTH + i.x as usize;
    buf[i] = c;
    w.update_with_buffer(buf, WIDTH, HEIGHT).unwrap()
}