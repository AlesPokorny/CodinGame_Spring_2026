pub mod bot;

use std::{
    collections::{HashSet, VecDeque},
    time::Instant,
};

use rand::{prelude::*, rng};

// use bot;

const DIRECTIONS: [(i32, i32); 4] = [(1, 0), (0, -1), (-1, 0), (0, 1)];

fn main() {
    bot::main();
    let mut rng = rng();

    let mut vec_time = 0;
    let mut hash_time = 0;

    for i in (0..100) {
        println!("run {}", i);
        let width = rng.random_range(10..20);
        let height = rng.random_range(10..20);

        let mut map = (0..height)
            .map(|_| (0..width).map(|_| 0).collect())
            .collect::<Vec<Vec<i32>>>();

        let start = (rng.random_range(0..width), rng.random_range(0..height));
        let mut end = (rng.random_range(0..width), rng.random_range(0..height));

        while end == start {
            end = (rng.random_range(0..width), rng.random_range(0..height));
        }

        map[end.1][end.0] = 1;

        let start_time = Instant::now();
        bfs_vec(&map, start, width, height);
        let end_time = start_time.elapsed();
        vec_time += end_time.as_micros();

        let start_time = Instant::now();
        bfs_hash(&map, start, width, height);
        let end_time = start_time.elapsed();
        hash_time += end_time.as_micros();
    }

    println!("Vec took {} micros", vec_time);
    println!("Hash took {} micros", hash_time);
}

fn bfs_hash(map: &Vec<Vec<i32>>, start: (usize, usize), width: usize, height: usize) {
    let mut queue = VecDeque::new();
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    queue.push_back(start);

    while let Some(pos) = queue.pop_front() {
        if !seen.insert(pos) {
            continue;
        }
        if map[pos.1][pos.0] == 1 {
            return;
        }

        let x = pos.0 as i32;
        let y = pos.1 as i32;

        for (dir_x, dir_y) in DIRECTIONS {
            let new_x = x + dir_x;
            let new_y = y + dir_y;

            if !(0..width as i32).contains(&new_x) | (!(0..height as i32).contains(&new_y)) {
                continue;
            }
            queue.push_back((new_x as usize, new_y as usize));
        }
    }
}

fn bfs_vec(map: &Vec<Vec<i32>>, start: (usize, usize), width: usize, height: usize) {
    let mut queue = VecDeque::new();
    let mut seen: Vec<Vec<bool>> = (0..height)
        .map(|_| (0..width).map(|_| false).collect())
        .collect::<Vec<Vec<bool>>>();
    queue.push_back(start);

    while let Some(pos) = queue.pop_front() {
        if seen[pos.1][pos.0] {
            continue;
        }
        seen[pos.1][pos.0] = true;
        if map[pos.1][pos.0] == 1 {
            return;
        }

        let x = pos.0 as i32;
        let y = pos.1 as i32;

        for (dir_x, dir_y) in DIRECTIONS {
            let new_x = x + dir_x;
            let new_y = y + dir_y;

            if !(0..width as i32).contains(&new_x) | (!(0..height as i32).contains(&new_y)) {
                continue;
            }
            queue.push_back((new_x as usize, new_y as usize));
        }
    }
}
