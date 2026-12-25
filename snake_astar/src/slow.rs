use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::hash::Hash;
use either::Either;
use glam::{i16vec2, u16vec2, I16Vec2, U8Vec2};
use minifb::Key::{D, L, N, R, U};
use rayon::prelude::*;
use crate::{HEIGHT, WIDTH};
use crate::snake::Game;
const BOUNDARY: I16Vec2 = i16vec2((WIDTH - 1) as i16, (HEIGHT - 1) as i16);
const D2D: [[[I16Vec2; 3]; 3]; 3] = [
    [
        [I16Vec2::ZERO, I16Vec2::ZERO, I16Vec2::ZERO],
        [I16Vec2::NEG_Y, I16Vec2::X, I16Vec2::NEG_X], // -y
        [I16Vec2::ZERO, I16Vec2::ZERO, I16Vec2::ZERO],
    ],[
        [I16Vec2::NEG_X, I16Vec2::Y, I16Vec2::NEG_Y], // -x
        [I16Vec2::ZERO, I16Vec2::ZERO, I16Vec2::ZERO],
        [I16Vec2::X, I16Vec2::Y, I16Vec2::NEG_Y], // +x
    ],[
        [I16Vec2::ZERO, I16Vec2::ZERO, I16Vec2::ZERO],
        [I16Vec2::Y, I16Vec2::X, I16Vec2::NEG_X], // +y
        [I16Vec2::ZERO, I16Vec2::ZERO, I16Vec2::ZERO],
    ]
];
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
        // Some(other.f.cmp(&self.f))
    }
}

impl Ord for Tile {
    fn cmp(&self, other: &Tile) -> Ordering {
        other.f.cmp(&self.f).then(other.h.cmp(&self.h)).then(self.g.cmp(&other.g))
        // other.f.cmp(&self.f)
    }
}
impl Tile {
    fn new(p: I16Vec2, g: u16, t: I16Vec2, from: Option<I16Vec2>) -> Tile {
        let h = p.manhattan_distance(t);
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

// fn t_star(start_p: I16Vec2, dir: I16Vec2, end: I16Vec2, avoid_when: &[I16Vec2], avoid: &HashSet<I16Vec2>) -> Option<Vec<I16Vec2>> {
//     let mut open = BinaryHeap::<Tile>::new();
//     let mut open_set = HashSet::<I16Vec2>::new();
//     let start = Tile::new(start_p, 0, end, None);
//     open.push(start);
//     let mut closed = HashMap::new();
//     let mut f: Option<I16Vec2> = None;
//     let l = avoid_when.len();
//     let mut dir = I16Vec2::ZERO;
//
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
//         let to_avoid = &avoid_when[..e];
//
//         for new_p in tile.opts() {
//             // i wonder when its faster to hash instead of compare a bunch of data??
//             if avoid.contains(&new_p)
//                 || closed.contains_key(&new_p)
//                 || to_avoid.contains(&new_p) {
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
//                 if new_g as usize > l {
//                 //     let mut current = new_p;
//                 //     loop {
//                 //         let n = closed.get(&current);
//                 //         if n.is_none() { break }
//                 //         let n = n.unwrap().0;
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
//                 open_set.insert(new_p);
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

fn smonk(start_p: I16Vec2, mut dir: I16Vec2, mut avoid: HashSet<I16Vec2>) -> Option<Vec<I16Vec2>> {
    let mut path = vec![];
    let mut current = start_p;
    let mut perp = I16Vec2::ZERO;
    let mut np = I16Vec2::ZERO;
    loop {
        perp = dir.perp();
        np = current + perp;
        if {
            let mut c = 0;
            if !avoid.contains(&(np + perp)) {c+=1}
            if !avoid.contains(&(np + dir)) {c+=1}
            if !avoid.contains(&(np - dir)) {c+=1}
            c > 1
        } {
            if !avoid.contains(&np) {
                path.push(perp);
                avoid.insert(np);
                current = np;
                dir = perp;
                continue
            }
        }
        np = current + dir;
        if {
            let mut c = 0;
            if !avoid.contains(&(np + dir)) {c+=1}
            if !avoid.contains(&(np + perp)) {c+=1}
            if !avoid.contains(&(np - perp)) {c+=1}
            c > 1
        } {
            if !avoid.contains(&np) {
                path.push(dir);
                avoid.insert(np);
                current = np;
                continue
            }
        }

        perp = -perp;
        np = current + perp;
        if {
            let mut c = 0;
            if !avoid.contains(&(np + perp)) {c+=1}
            if !avoid.contains(&(np + dir)) {c+=1}
            if !avoid.contains(&(np - dir)) {c+=1}
            c > 1
        } {
            if !avoid.contains(&np) {
                path.push(perp);
                avoid.insert(np);
                current = np;
                dir = perp;
            }
        }
        break
    }
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}
fn b_star(start_p: I16Vec2, end: I16Vec2, avoid_when: &Vec<I16Vec2>, avoid: &HashSet<I16Vec2>) -> Option<Vec<I16Vec2>> {
    let mut open = BinaryHeap::<Tile>::new();
    let mut open_set = HashSet::<I16Vec2>::new();
    let start = Tile::new(start_p, 0, end, None);
    open.push(start);
    let mut closed: HashMap<I16Vec2, (I16Vec2, u16)> = HashMap::new();
    let mut f: Option<I16Vec2> = None;
    let l = avoid_when.len();
    while let Some(tile) = open.pop() {
        let p = tile.p;
        if p == end {
            f = Some(tile.from);
            break;
            // if b {
            //     f = Some(tile.from);
            //     break;
            // } else {
            // let mut tail = I16Vec2::ZERO;
            // let mut avo = Vec::new();
            // // avo.push(start_p);
            // avo.push(tile.from);
            // let mut current = tile.from;
            // let mut ll = l + 1;
            // let mut o = true;
            // loop {
            //     ll -= 1;
            //     let n = closed.get(&current);
            //     if n.is_none() { o = false; break}
            //     let n = n.unwrap().0;
            //     if ll == 0 || n == current {
            //         tail = n;
            //         break
            //     }
            //     avo.push(n);
            //     current = n;
            // }
            // if o && a_star(end, tail, avoid, true).is_some() {
            //     f = Some(tile.from);
            //     break;
            // }
        }
    open_set.insert(p);
        closed.insert(p, (tile.from, tile.g));
        let new_g: u16 = tile.g + 1;
        let e = l.saturating_sub(new_g as usize);
        let to_avoid = &avoid_when[..e];

        'neighbors: for new_p in tile.opts() {
            // i wonder when its faster to hash instead of compare a bunch of data??
            if avoid.contains(&new_p)
                || closed.contains_key(&new_p)
                || to_avoid.contains(&new_p) {
                continue
            }
            if let Some((old_p, old_g)) = closed.get_mut(&new_p) {
                if new_g >= *old_g {
                    continue
                }
                *old_p = new_p;
                *old_g = new_g;
            }
            if !open_set.contains(&new_p) {
                // if a_star(new_p, tail, )

                // if new_g as usize > l {
                //     let mut current = new_p;
                //     loop {
                //         let n = closed.get(&current);
                //         if n.is_none() { break }
                //         let n = n.unwrap().0;
                //         if n == current {
                //             if n != start_p {
                //                 println!("im useful?");
                //                 continue 'neighbors;
                //             } else {
                //                 break
                //             }
                //         }
                //         current = n;
                //     }
                // }
                open_set.insert(new_p);
                open.push(Tile::new(new_p, new_g, end, Some(p)))
            }
        }
    }
    if let Some(parent) = f {
        let mut path = vec![end-parent];
        let mut current = parent;
        loop {
            let n = closed.get(&current).unwrap().0;
            if n == current {
                return Some(path)
            }
            path.push(current-n);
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
pub fn pain(start_p: I16Vec2, game: &Game) -> Option<Vec<I16Vec2>> {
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

        // println!("b");
    // if let Some(res) = a_star(start_p, end, &avoid) {
    //     return Some(res);
    // }
    let avoid_when =
        game.body.iter().map(|t| {
            i16vec2((t % WIDTH) as i16, (t / WIDTH) as i16)
        }).collect::<Vec<I16Vec2>>();
    if let Some(res) = b_star(start_p, end, &avoid_when, &avoid) {
        return Some(res);
    }
    if let Some(res) = b_star(start_p, tail, &avoid_when, &avoid) {
        return Some(res);
    }
    if let Some(res) = b_star(end, start_p, &avoid_when, &avoid) {
        return Some(res.into_iter().rev().map(|v| -v).collect());
    }
    for v in avoid_when.iter() { avoid.insert(*v); }
    // let me_buy_some_time = {
    //     a_star()
    //
    // }
    println!("a");
    smonk(start_p, start_p-avoid_when.first().unwrap(), avoid)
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
        // None

}
fn a_star(start_p: I16Vec2, end: I16Vec2, avoid: &HashSet<I16Vec2>) -> Option<Vec<I16Vec2>> {
    let mut open = BinaryHeap::<Tile>::new();
    let mut open_set = HashSet::<I16Vec2>::new();
    let start = Tile::new(start_p, 0, end, None);
    open.push(start);
    let mut closed = HashMap::new();
    let mut f: Option<I16Vec2> = None;
    while let Some(tile) = open.pop() {
        let p = tile.p;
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
            if let Some((old_p, old_g)) = closed.get_mut(&new_p) {
                if new_g >= *old_g {
                    continue
                }
                *old_p = new_p;
                *old_g = new_g;
            }
            if !open_set.contains(&new_p) {
                open_set.insert(new_p);
                open.push(Tile::new(new_p, new_g, end, Some(p)))
            }
        }
    }
    if !closed.is_empty() && let Some(parent) = f {
        let mut path = vec![end-parent];
        let mut current = parent;
        loop {
            let n = closed.get(&current).unwrap().0;
            if n == current {
                return Some(path)
            }
            path.push(current-n);
            current = n;
        }
    }
    else { None }
    // else {
    //     try_stall_a(closed)
    // }
}