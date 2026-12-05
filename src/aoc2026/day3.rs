use crate::common::day::{Day, Question};
use itertools::Itertools;
use std::cmp::min;
use std::slice::Iter;

pub struct Day3 {}

impl Day for Day3 {
    fn question(&self, input: &str, question: Question) {
        let map = read_map(input);
        let map_ref = &map;
        let x: usize = all_trees(&map)
            .map(|(i, j)| count_squares(&map, &i, &j))
            .sum();
        println!("Q1: {}", x);
        let q2_res = q2(&map);
        println!("Q2: {}", q2_res);
    }

    fn test_data(&self) -> String {
        "#.#.#
.....
#.#.#
.....
#.#.#"
            .to_string()
    }
}

fn read_map(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

fn count_squares(map: &Vec<Vec<char>>, i: &usize, j: &usize) -> usize {
    let rem_right = map.len() - i - 1;
    // println!("{} {}", j, map[0].len());
    let rem_down = map[0].len() - j - 1;
    let remaining = min(rem_down, rem_right);
    (1..remaining + 1)
        .filter(|size| is_square(map, i, j, size))
        .count()
}

struct Rectangle {
    top_left: (usize, usize),
    side: (isize, isize),
}

fn q2(map: &Vec<Vec<char>>) -> usize {
    let rects = all_trees(&map)
        .flat_map(|(i1, j1)| {
            all_trees(&map).filter_map(move |(i2, j2)| {
                if i1 == i2 && j1 == j2 {
                    None
                } else {
                    let dx = i2 as isize - i1 as isize;
                    let dy = j2 as isize - j1 as isize;
                    let i3 = i1 as isize + dy;
                    let j3 = j1 as isize - dx;
                    let i4 = i2 as isize + dy;
                    let j4 = j2 as isize - dx;
                    println!("Considering {} {} with {} {}", i1, j1, dx, dy);
                    if i1 == 0 && j1 == 0 {
                        println!(
                            "  i2={} j2={} i3={} j3={}, i4={}, j4={}",
                            i2, j2, i3, j3, i4, j4
                        );
                        println!(
                            "2 is tree={} 3 is tree={} 4 is tree={}",
                            is_tree(&map, &(i2 as isize), &(j2 as isize)),
                            is_tree(&map, &i3, &j3),
                            is_tree(&map, &i4, &j4)
                        );
                    }
                    if dx >= 0 && dy > 0 && is_tree(&map, &i3, &j3) && is_tree(&map, &i4, &j4) {
                        println!("IMIN");
                        Some(Rectangle {
                            top_left: (i1, j1),
                            side: (dx, dy),
                        })
                    } else {
                        None
                    }
                }
            })
        })
        .collect_vec();
    for r in &rects {
        println!(
            "Rect: i={} j={} side: dx={} dy={}",
            r.top_left.0, r.top_left.1, r.side.0, r.side.1
        );
    }
    rects.len()
}

fn all_trees(map: &Vec<Vec<char>>) -> impl Iterator<Item = (usize, usize)> + use<'_> {
    map.iter().enumerate().flat_map(|(i, row)| {
        row.iter().enumerate().filter_map(move |(j, ch)| match *ch {
            '#' => Some((i, j)),
            _ => None,
        })
    })
}

fn is_square(map: &Vec<Vec<char>>, i: &usize, j: &usize, size: &usize) -> bool {
    map[i + size][*j] == '#' && map[*i][j + size] == '#' && map[i + size][j + size] == '#'
}

fn is_tree(map: &Vec<Vec<char>>, i: &isize, j: &isize) -> bool {
    *i >= 0
        && *i < map.len() as isize
        && *j >= 0
        && *j < map[0].len() as isize
        && map[*i as usize][*j as usize] == '#'
}
