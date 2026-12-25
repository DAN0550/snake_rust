// use std::collections::VecDeque;
// use ahash::AHashSet;
// use rayon::prelude::*;
// use crate::{HEIGHT, WIDTH};
// use ahash::HashSetExt;
//
// const R: (i8, i8) = (1, 0);
// const U: (i8, i8) = (0, -1);
// const L: (i8, i8) = (-1, 0);
// const D: (i8, i8) = (0, 1);
// const N: (i8, i8) = (0, 0);
//
// const D2D: [[[(i8, i8); 3]; 3]; 3] = [
//     [
//         [N, N, N],
//         [U, R, L],
//         [N, N, N],
//     ],[
//         [L, U, D],
//         [N, N, N],
//         [R, D, U],
//     ],[
//         [N, N, N],
//         [D, L, R],
//         [N, N, N],
//     ]
// ];
//
// pub struct State {
//     pub h0: i8, pub h1: i8,
//     pub t0: i8, pub t1: i8,
//     pub d0: i8, pub d1: i8,
//     pub a0: i8, pub a1: i8,
//     pub tail: VecDeque<(i8, i8, i8, i8)>,
//     pub free: Vec<(i8, i8)>,
// }
// impl State {
//     fn ava(&self) -> Vec<(i8, i8, i8, i8, bool)> {
//         let (h0, h1) = (self.h0, self.h1);
//         let (a0, a1) = (self.a0, self.a1);
//         let (t0, t1) = (self.t0, self.t1);
//         D2D[(self.d1 + 1) as usize][(self.d0 + 1) as usize]
//             .iter()
//             .filter_map(|(d0, d1)| {
//                 let (n0, n1) = (h0 + *d0, h1 + *d1);
//                 let b = (a0, a1) == (n0, n1);
//                 if !self.free.contains(&(n0, n1)) || (n0, n1) == (t0, t1) {
//                     Some((n0, n1, *d0, *d1, b))
//                 } else { None }
//             }).collect()
//     }
//     fn ava_s(&self) -> Vec<(i8, i8, i8, i8, f32)> {
//         let mut res = self.ava();
//         let (a0, a1) = (self.a0, self.a1);
//         let res = res.map(|(x, y, dx, dy, b)| {
//             (*x, *y, *dx, *dy, (*x.abs_diff(a0) as f32).hypot(*y.abs_diff(a1) as f32))
//         })
//     }
// }
// pub fn sugma(
//     (h0, h1): (i8, i8),
//     (d0, d1): (i8, i8),
//     (a0, a1): (i8, i8),
//     tail: &mut VecDeque<[(i8, i8); 2]>,
//     free: &mut [(i8, i8)],
// ) {
//
// }
// pub fn ligma(
//     g: &[[u8; WIDTH]; HEIGHT],
//     head: (i8, i8),
//     tail: &mut VecDeque<(i8, i8)>,
//     direction: (i8, i8),
//     apple: (i8, i8),
//     mut ll: usize,
// ) -> Option<(i8, i8, i8, i8, f32, u8)> {
//     let (h0, h1) = head;
//     let (a0, a1) = apple;
//     let (d0, d1) = direction;
//     let paths = find_paths(g, h0, h1, d0, d1, a0, a1, (h0.abs_diff(a0) as f32).hypot(h1.abs_diff(a1) as f32));
//
//     paths.par_iter().enumerate().filter_map( |(i, (hx, hy, dx, dy, f, t))| {
//         let mut l = ll;
//         let mut grid: [[u8; 20]; 20] = *g;
//         let mut ta = tail.clone();
//         if *t == 1 {
//             return None;
//         }
//         let (mut tx, mut ty) = (-1i8, -1i8);
//         if *t == 0 {
//             (tx, ty) = ta.pop_back().unwrap().to_owned();
//             grid[ty as usize][tx as usize] = 0;
//         } else {
//             // l += 1;
//             (tx, ty) = tail.back().unwrap().to_owned();
//         }
//         let (hx, hy) = (*hx, *hy);
//         grid[hy as usize][hx as usize] = 1;
//
//         let r = find_paths(&grid, hx, hy, *dx, *dy, a0, a1, *f);
//         // let vv = (tx, ty);
//         // let s = if *t == 0 { tail.back().unwrap_or(&vv) } else { &vv };
//         if r.par_iter().any(|(head_x, head_y, _dix, _diy, _, tile)| {
//             // let mut visited = AHashSet::with_capacity(l*l);
//             // visited.insert((*head_x, *head_y));
//             // let mut tai = tail.clone();
//             ((*tile != 1)||(*head_x == tx && *head_y == ty))
//                 // && floodfill(&grid, (*head_x, *head_y), &mut tai, (*dix, *diy), &mut visited, if *tile == 2 {l+1} else {l}, 0).1
//         }) {
//             Some(paths[i])
//         } else {None}
//
//         // if *t == 0 {
//         //     grid[ty as usize][tx as usize] = 1;
//         //     tail.push_back((tx, ty));
//         // } else { l -= 1 }
//         // grid[hy as usize][hx as usize] = o;
//     })
//     // ok.iter().map(|i| {
//     //     let mut p = paths[*i];
//     //     p.4 += eval(grid, p.0, p.1, p.2, p.3);
//     //     p
//     // })
//     //     .min_by(|a, b| a.4.partial_cmp(&b.4).expect("REASON"))
//     // ok.iter()
//         .min_by(|a, b| a.4.partial_cmp(&b.4).expect("REASON"))
//
// }
// fn floodfill(
//     grid: &[[u8; WIDTH]; HEIGHT],
//     head: (i8, i8),
//     tail: &mut VecDeque<(i8, i8)>,
//     dir: (i8, i8),
//     visited: &mut AHashSet<(i8, i8)>,
//     l: usize, s: usize
// ) -> (usize, bool) {
//     if s == l {
//         return (s, true);
//     }
//     let (h0, h1) = head;
//     let mut res = vec![];
//     tail.push_front((h0, h1));
//     let (tx, ty) = tail.pop_back().unwrap().to_owned();
//     for (dx, dy) in D2D[(dir.1+1) as usize][(dir.0+1) as usize] {
//         let (nx, ny) = (h0+dx, h1+dy);
//         let v = grid[ny as usize][nx as usize];
//         if (v != 1 || (nx == tx && ny == ty)) && visited.insert((nx, ny)) {
//             if v == 0 {
//                 let r = floodfill(grid, (nx, ny), tail, (dx, dy), visited, l, s+1);
//                 if r.1 {
//                     return r;
//                 } else {
//                     res.push(r);
//                 }
//             } else if v == 2 {
//                 tail.push_back((tx, ty));
//                 let r = floodfill(grid, (nx, ny), tail, (dx, dy), visited, l+1, s+1);
//                 if r.1 {
//                     return r;
//                 } else {
//                     res.push(r);
//                 }
//                 tail.pop_back();
//             }
//             visited.remove(&(nx, ny));
//         }
//     }
//     tail.pop_front().unwrap();
//     tail.push_back((tx, ty));
//     if res.is_empty() {
//         (l, visited.len() >= l)
//     } else {
//         let mut ma = 0;
//         for (le, b) in res {
//             if b && le > ma {
//                 ma = le
//             }
//         }
//         if ma != 0 {
//             return (ma, true);
//         }
//         (0, false)
//     }
// }
// // fn ff(
// //     grid: &[[u8; WIDTH]; HEIGHT],
// //     h0: i8, h1: i8,
// //     l: usize,
// //     tx: i8, ty: i8
// // ) -> bool {
// //     let mut visited: AHashSet<(i8, i8)> = AHashSet::new();
// //     let mut free: AHashSet<(i8, i8)> = AHashSet::new();
// //     let mut offof = Vec::new();
// //     offof.push((h0, h1));
// //     while let Some((x, y)) = offof.pop() {
// //         for (dx, dy) in [(-1i8, 0i8), (1i8, 1i8), (0i8, -1i8), (0i8, 1i8)] {
// //             let (nx, ny) = (x + dx, y + dy);
// //             if visited.insert((nx, ny)) && grid[ny as usize][nx as usize] != 1 {
// //                 free.insert((nx, ny));
// //                 offof.push((nx, ny));
// //             }
// //         }
// //     }
// //     free.len() >= l
// //     ||
// //         visited.contains(&(tx, ty)) | free.contains(&(tx, ty))
// // }
//
// fn eval(
//     grid: &[[u8; WIDTH]; HEIGHT],
//     h0: i8, h1: i8,
//     d0: i8, d1: i8,
// ) -> f32 {
//     let mut v = 0f32;
//     for (dx, dy) in D2D[(d1 + 1) as usize][(d0 + 1) as usize].iter() {
//         let (nx, ny) = ((h0 + dx) as usize, (h1 + dy) as usize);
//         match grid[ny][nx] {
//             0 => { v -= 0.5 },
//             1 => { v += 1. },
//             _ => { v -= 1.5 },
//         }
//
//     }
//     v
// }
// fn find_paths(
//     grid: &[[u8; WIDTH]; HEIGHT],
//     h0: i8, h1: i8,
//     d0: i8, d1: i8,
//     a0: i8, a1: i8,
//     f: f32
// ) -> Vec<(i8, i8, i8, i8, f32, u8)> {
//     D2D[(d1 + 1) as usize][(d0 + 1) as usize].iter()
//         .map(|(dx, dy)| {
//         let (nx, ny): (i8, i8) = (h0 + dx, h1 + dy);
//         let v = grid[ny as usize][nx as usize];
//         (nx, ny, *dx, *dy, (nx.abs_diff(a0) as f32).hypot(ny.abs_diff(a1) as f32) + f, v)
//     }).collect::<Vec<(i8, i8, i8, i8, f32, u8)>>()
// }
// fn can_reach(
//     grid: &[[u8; WIDTH]; HEIGHT],
//     h0: i8, h1: i8,
//     e0: i8, e1: i8,
//     d0: i8, d1: i8,
//     free: Option<(i8, i8)>
// ) -> bool {
//     if h0 == e0 && h1 == e1 { return true; }
//     let mut visited = vec![vec![false; WIDTH]; HEIGHT];
//     let mut q = VecDeque::new();
//     q.push_back((h0 as isize, h1 as isize, d0 as isize, d1 as isize));
//     visited[h1 as usize][h0 as usize] = true;
//
//     while let Some((x, y, dix, diy)) = q.pop_front() {
//         for (dx, dy) in D2D[(1 + diy) as usize][(1 + dix) as usize] {
//             let (nx, ny) = ((x + dx as isize) as usize, (y + dy as isize) as usize);
//             if visited[ny][nx] { continue; }
//             let v = grid[ny][nx];
//             let is_free = if let Some((fx, fy)) = free {
//                 v != 1 || (nx as i8 == fx && ny as i8 == fy)
//             } else { v != 1 };
//
//             if !is_free { continue; }
//
//             if nx as i8 == e0 && ny as i8 == e1 { return true; }
//
//             visited[ny][nx] = true;
//             q.push_back((nx as isize, ny as isize, dx as isize, dy as isize));
//         }
//     }
//     false
// }