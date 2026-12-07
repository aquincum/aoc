use crate::aoc2023::day10::Coord;
use crate::common::day::{Day, Question};
use itertools::Itertools;
use std::collections::{HashMap, HashSet};

pub struct Day6 {}

fn layer_size(mesh: &Mesh, depth: Option<usize>) -> usize {
    mesh.iter().filter(|(_, n)| n.depth == depth).count()
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Weaving {
    Top,
    Middle,
    Bottom,
    Corner,
    TopCorner,
    MiddleCorner,
}
impl Day for Day6 {
    fn question(&self, input: &str, question: Question) {
        let mut mesh = read_mesh(input);
        complete_links(&mut mesh);
        build_depths(&mut mesh);
        let deepest = find_deepest(&mesh);
        println!("Q1: {}", deepest);
        let deepest_depth = mesh.get(&deepest).unwrap().depth.unwrap();
        println!("Q1 depth: {}", deepest_depth);
        for i in 0..deepest_depth + 1 {
            println!("Depth at {}: {}", i, layer_size(&mesh, Some(i)));
        }
        println!("Depthless: {}", layer_size(&mesh, None));

        // q2 lol
        // let first_corner = mesh
        //     .iter()
        //     .filter(|(_, v)| v.links.len() == 2)
        //     .nth(0)
        //     .unwrap();
        // let mut current = *first_corner.0;
        let mut current = 1361; // just consistency
        let mut cx = 0;
        let mut cy = 0;
        let mut cyd = 1isize;
        mesh.entry(current)
            .and_modify(|v| v.coords = Some(Coord(cx, cy)));
        let mut weaving_loc = Weaving::Top;
        loop {
            let next = next_coord_victim(&mut mesh, &current, weaving_loc);
            weaving_loc = match weaving_loc {
                Weaving::Corner => Weaving::Middle,
                Weaving::TopCorner => Weaving::Middle,
                x => x,
            };
            if next.is_none() {
                // turn the corner
                weaving_loc = match weaving_loc {
                    Weaving::Top => Weaving::TopCorner,
                    _ => Weaving::MiddleCorner,
                };

                let next = next_coord_victim(&mut mesh, &current, weaving_loc);
                if next.is_none() {
                    break;
                }
                current = next.unwrap();
                cy = (cy as isize + cyd) as usize;
                mesh.entry(current)
                    .and_modify(|v| v.coords = Some(Coord(cx, cy)));
                cx += 1;
                cyd *= -1;
                weaving_loc = Weaving::Corner;
            } else {
                current = next.unwrap();
                cy = (cy as isize + cyd) as usize;
                mesh.entry(current)
                    .and_modify(|v| v.coords = Some(Coord(cx, cy)));
            }
        }
        println!(
            "Toprow: {}",
            mesh.iter()
                .filter(|(_, n)| n.coords.unwrap_or(Coord(10, 10)).0 == 0)
                .count()
        );
        println!(
            "No coords: {}",
            mesh.iter().filter(|(_, n)| n.coords.is_none()).count()
        );
        print_map(&mesh);
        // Self::print_first_row(&mut mesh, deepest_depth);
    }

    fn test_data(&self) -> String {
        "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
        .to_string()
    }
}

fn print_map(mesh: &Mesh) {
    let coordmap = mesh
        .iter()
        .filter_map(|(label, node)| {
            if let Some(coords) = node.coords {
                Some(((coords.0, coords.1), label))
            } else {
                None
            }
        })
        .collect::<HashMap<_, _>>();

    for row in 0..42 {
        for col in 0..42 {
            print!(
                "{:5} ",
                coordmap
                    .get(&(row, col))
                    .map(|n| format!("{}", n))
                    .unwrap_or("-".to_string())
            );
        }
        println!();
    }

    println!();
    print_node(mesh, 1);
    print_node(mesh, 2);
    print_node(mesh, 3);
    print_node(mesh, 2026);
}

fn print_node(mesh: &Mesh, id: usize) {
    println!(
        "{:5} -- {}",
        id,
        mesh.get(&id)
            .unwrap()
            .coords
            .map(|c| format!("({}, {})", c.0, c.1))
            .unwrap_or("no coord".to_string())
    )
}

impl Day6 {
    fn print_first_row(mesh: &mut Mesh, deepest_depth: usize) {
        for i in 0..deepest_depth + 1 {
            println!(
                "({},{}): {}",
                0,
                i,
                mesh.iter()
                    .filter(|(_, v)| v.coords == Some(Coord(0, i)))
                    .map(|(label, _)| label)
                    .join(",")
            );
        }
    }
}

fn next_coord_victim(mut mesh: &mut Mesh, current: &usize, weaving: Weaving) -> Option<usize> {
    let neighbors = match weaving {
        Weaving::Top => 3,
        Weaving::Middle => 4,
        Weaving::Bottom => 3,
        Weaving::Corner => 3,
        Weaving::TopCorner => 2,
        Weaving::MiddleCorner => 3,
    };
    mesh.get(&current)
        .unwrap()
        .links
        .iter()
        .filter(|l| {
            let node = mesh.get(l).unwrap();
            node.links
                .iter()
                // .filter(|l| mesh.get(&l).unwrap().coords.is_none())
                .count()
                == neighbors
                && node.coords.is_none()
        })
        .filter(|l| {
            let node = mesh.get(l).unwrap();
            weaving == Weaving::Top
                || node
                    .links
                    .iter()
                    .filter(|l| mesh.get(&l).unwrap().coords.is_some())
                    .count()
                    == if weaving == Weaving::Middle || weaving == Weaving::MiddleCorner {
                        2
                    } else {
                        1
                    }
        })
        .nth(0)
        .map(|l| *l)
}

struct Node {
    links: HashSet<usize>,
    depth: Option<usize>,
    coords: Option<Coord>,
}

type Mesh = HashMap<usize, Node>;
fn read_mesh(input: &str) -> Mesh {
    input
        .lines()
        .map(|line| {
            let parts: (&str, &str) = line.split("-").collect_tuple().unwrap();
            let label: usize = parts.0.parse().unwrap();
            let links = parts.1.split(",").map(|s| s.parse().unwrap()).collect();
            (
                label,
                Node {
                    links,
                    depth: None,
                    coords: None,
                },
            )
        })
        .collect()
}

fn complete_links(mesh: &mut Mesh) {
    let reverse_edges: Vec<(usize, usize)> = mesh
        .iter()
        .flat_map(|(&label, node)| node.links.iter().map(move |&other| (other, label)))
        .collect();
    for (from, to) in reverse_edges {
        mesh.entry(from)
            .or_insert_with(|| Node {
                links: HashSet::new(),
                depth: None,
                coords: None,
            })
            .links
            .insert(to);
    }
}

fn build_depths(mesh: &mut Mesh) {
    find_edge(mesh);
    let mut curr_depth = 0usize;
    while mesh.iter().any(|(_, v)| v.depth.is_none()) {
        let new_deep_ones: HashSet<_> = mesh
            .iter()
            .filter(|(_, v)| v.depth == Some(curr_depth))
            .flat_map(|(_, v)| v.links.iter().cloned())
            .collect();
        curr_depth += 1;
        mesh.iter_mut()
            .filter(|(l, v)| new_deep_ones.contains(l) && v.depth.is_none())
            .for_each(|(_, v)| {
                v.depth = Some(curr_depth);
            });
    }
}

fn find_deepest(mesh: &Mesh) -> usize {
    *mesh
        .iter()
        .max_by_key(|(_, v)| v.depth.unwrap_or(0))
        .unwrap()
        .0
}

// claude helped refactor lmao
fn find_edge(mesh: &mut Mesh) {
    mesh.values_mut()
        .filter(|node| node.links.len() < 4)
        .for_each(|node| node.depth = Some(0));
}

// 2 passes
// fn find_edge(mesh: &mut Mesh) {
//
//
//     let edges = mesh
//         .iter()
//         .filter(|(label, mut node)| node.links.len() < 4)
//         .map(|(label, _)| *label)
//         .collect_vec();
//
//     for i in edges {
//         mesh.entry(i).and_modify(|node| {
//             node.depth = Some(0);
//         });
//     }
// }
