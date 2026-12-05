use crate::common::day::{Day, Question};
use itertools::Itertools;
use phf::phf_map;

pub struct Day2 {}

impl Day for Day2 {
    fn question(&self, input: &str, question: Question) {
        let steps = input.chars().collect::<Vec<char>>();
        let q1 = solve(&steps);
        println!("Q1: {}", q1.0);
        let for_q2 = arrange_for_q1(&steps);
        println!("For q2: {}", for_q2.iter().collect::<String>());
        let q2 = solve(&for_q2);
        println!("Q2: {}", q2.0);
    }

    fn test_data(&self) -> String {
        "obbvb".to_string()
    }
}

fn solve(steps: &Vec<char>) -> (u128, char) {
    steps.iter().fold((0u128, 'r'), |(sofar, from), to| {
        println!("{} to {}, dist {}", from, *to, distance(from, *to));
        (sofar + distance(from, *to), *to)
    })
}

const RAINBOW: phf::Map<char, i8> = phf_map! {
    'r' => 0,
    'o' => 1,
    'y' => 2,
    'g' => 3,
    'b' => 4,
    'v' => 5,
};

fn distance(from: char, to: char) -> u128 {
    let dist = RAINBOW.get(&to).unwrap() - RAINBOW.get(&from).unwrap();
    println!("Distance: {}", dist);
    match dist {
        n if n <= 0 => (n + 6) as u128,
        n => n as u128,
    }
}

fn arrange_for_q1(program: &Vec<char>) -> Vec<char> {
    program
        .iter()
        .sorted_by(|c1, c2| {
            let i1 = RAINBOW.get(c1).unwrap();
            let i2 = RAINBOW.get(c2).unwrap();
            let i1 = if *i1 == 0 { 6 } else { *i1 };
            let i2 = if *i2 == 0 { 6 } else { *i2 };
            i2.cmp(&i1)
        })
        .map(|c| *c)
        .collect_vec()
}
