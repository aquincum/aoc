use crate::common::day::{Day, Question};
use itertools::Itertools;
use std::collections::HashSet;
use std::str::FromStr;

pub struct Day5 {}

impl Day for Day5 {
    fn question(&self, input: &str, question: Question) {
        playground();
        let buttons: Result<Vec<_>, _> = input.split(" ").map(|s| Operation::from_str(s)).collect();
        if buttons.is_err() {
            println!("Error parsing: {}", buttons.err().unwrap());
            return;
        }
        let buttons = buttons.unwrap();
        let mut seen = HashSet::new();
        seen.insert(0u128);
        for i in 0..3 {
            let mut new_seen = seen.clone();
            for n in &seen {
                for button in &buttons {
                    let new_n = button.execute(*n);
                    new_seen.insert(new_n);
                }
            }
            let a = seen == new_seen;
            seen = new_seen;
        }
        let q1 = seen.iter().sum::<u128>();
        println!("{:?}", seen.iter().sorted());
        println!("Q1: {}", q1);

        let mut seen = HashSet::new();
        seen.insert(0u128);
        let mut changed = true;
        while changed {
            let mut new_seen = seen.clone();
            for n in &seen {
                for button in &buttons {
                    let new_n = button.execute(*n);
                    if new_n < 10000 {
                        new_seen.insert(new_n);
                    }
                }
            }
            changed = seen != new_seen;
            seen = new_seen;
        }
        let q2 = seen.iter().sum::<u128>();
        // println!("{:?}", seen.iter().sorted());
        println!("Q2: {}", q2);
    }

    fn test_data(&self) -> String {
        "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()
    }
}

enum Operation {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Translate(u8, u8),
    Octal,
    Backspace,
}

impl FromStr for Operation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use Operation::*;
        let s = s
            .strip_prefix('[')
            .ok_or(format!("Invalid operation: {}", s))?
            .strip_suffix(']')
            .ok_or(format!("Invalid operation: {}", s))?;
        let transl_split = s.split("->").collect_vec();
        let first_char = s.chars().nth(0).ok_or("No content?".to_string())?;
        if transl_split.len() == 2 {
            let o1 = transl_split[0].parse().map_err(|e| format!("PIE {}", e))?;
            let o2 = transl_split[1].parse().map_err(|e| format!("PIE {}", e))?;
            Ok(Translate(o1, o2))
        } else if s == "oct" {
            Ok(Octal)
        } else if s == "bksp" {
            Ok(Backspace)
        } else if first_char == '*' {
            let op = s
                .strip_prefix("*")
                .unwrap()
                .parse()
                .map_err(|e| format!("PIE {}", e))?;
            Ok(Multiply(op))
        } else if first_char == '/' {
            let op = s
                .strip_prefix("/")
                .unwrap()
                .parse()
                .map_err(|e| format!("PIE {}", e))?;
            Ok(Divide(op))
        } else {
            let op = s.parse().map_err(|e| format!("PIE {}", e))?;
            Ok(Append(op))
        }
    }
}

impl Operation {
    fn execute(&self, n: u128) -> u128 {
        match self {
            Operation::Append(x) => n * 10 + *x as u128,
            Operation::Multiply(x) => n * (*x as u128),
            Operation::Divide(x) => n / (*x as u128),
            Operation::Translate(from, to) => {
                let mut n_digits = format!("{}", n).chars().collect_vec();
                let from_digit = char::from_digit(*from as u32, 10).unwrap();
                let to_digit = char::from_digit(*to as u32, 10).unwrap();
                for i in 0..n_digits.len() {
                    if n_digits[i] == from_digit {
                        n_digits[i] = to_digit;
                    }
                }
                n_digits
                    .iter()
                    .rev()
                    .enumerate()
                    .fold(0u128, |sofar, (i, dig)| {
                        sofar + dig.to_digit(10).unwrap() as u128 * 10u128.pow(i as u32)
                    })
            }
            Operation::Octal => format!("{:o}", n).parse().unwrap(),
            Operation::Backspace => (n - (n % 10)) / 10,
        }
    }
}

fn playground() {
    let op1 = Operation::Append(9);
    let op2 = Operation::Multiply(9);
    let op3 = Operation::Translate(1, 9);
    let x = op3.execute(op2.execute(op1.execute(0)));
    println!("{}", x);
}
