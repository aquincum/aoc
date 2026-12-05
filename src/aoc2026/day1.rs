use crate::common::day::{Day, Question};
use itertools::Itertools;
use std::collections::HashMap;

pub struct Day1 {}

impl Day for Day1 {
    fn question(&self, input: &str, question: Question) {
        let counter = build_counter(input);
        let resp = match question {
            Question::First => q1(counter),
            Question::Second => q2(counter),
        };
        match resp {
            Ok(x) => println!("Result is {}", x),
            Err(e) => println!("Error: {}", e),
        };
    }

    fn test_data(&self) -> String {
        "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
        .to_string()
    }
}

fn q1(counter: Vec<(u128, usize)>) -> Result<u128, String> {
    let p = counter.iter().take(3).fold(1, |x, y| x * y.0);
    Ok(p)
}

fn build_counter(input: &str) -> Vec<(u128, usize)> {
    let nums: Vec<u128> = input.lines().map(|l| l.parse().unwrap()).collect();
    let counter = nums
        .into_iter()
        .counts()
        .into_iter()
        .sorted_by(|(_, i), (_, j)| j.cmp(i))
        .collect_vec();
    counter
}

fn q2(counter: Vec<(u128, usize)>) -> Result<u128, String> {
    let p = counter.iter().rev().take(3).fold(1, |x, y| x * y.0);
    Ok(p)
}
