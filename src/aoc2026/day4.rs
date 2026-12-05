use crate::common::day::{Day, Question};
use itertools::Itertools;

// utter garbage, can't run Q2 in human time
// worst case O(2ⁿ · n²) thank you klod

pub struct Day4 {}

impl Day for Day4 {
    fn question(&self, input: &str, question: Question) {
        let qs = input.lines().collect_vec();
        if question == Question::First {
            let q1 = qs.iter().map(|q| count_patterns(q)).sum::<usize>();
            println!("Q1: {}", q1);
        } else {
            let q2_str = qs.into_iter().join("");
            let q2 = count_patterns(&q2_str);
            println!("Q2: {}", q2);
        }
    }

    fn test_data(&self) -> String {
        "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
            .to_string()
    }
}

#[derive(Debug, Copy, Clone, PartialOrd, PartialEq, Eq, Ord)]
enum Bar {
    Color(char),
    Variable(u8),
}

fn build_barcode(s: &str) -> Vec<Bar> {
    let mut barcode = vec![];
    let mut vars = 0;
    for ch in s.chars() {
        match ch {
            '?' => {
                barcode.push(Bar::Variable(vars));
                vars += 1;
            }
            ch => barcode.push(Bar::Color(ch)),
        }
    }
    barcode
}

fn print_pattern(pattern: &Vec<Bar>) -> String {
    let mut s = String::with_capacity(pattern.len());
    for bar in pattern {
        match bar {
            Bar::Color(c) => s.push(*c),
            Bar::Variable(_) => s.push('?'),
        }
    }
    s
}

fn count_patterns(s: &str) -> usize {
    let s_as_chars = s.chars().collect();
    let mut patterns = vec![vec![]];
    for (i, c) in s.chars().enumerate() {
        let mut new_patterns = vec![];
        for pattern in patterns {
            if let Some(fit) = fits(&pattern, &s_as_chars, i) {
                println!("Pushed {} as fit", print_pattern(&fit));
                new_patterns.push(fit);
            }
            let newbar = if c == '?' {
                let new_index = pattern
                    .iter()
                    .filter_map(|x| match x {
                        Bar::Variable(vi) => Some(vi),
                        _ => None,
                    })
                    .max()
                    .map(|n| n + 1)
                    .unwrap_or(0);
                Bar::Variable(new_index)
            } else {
                Bar::Color(c)
            };
            let default_extension = vec![pattern, vec![newbar]].concat();
            if fits(&default_extension, &s_as_chars, i).is_some() {
                println!("Adding default {}", print_pattern(&default_extension));
                new_patterns.push(default_extension);
            }
        }
        patterns = new_patterns;
    }
    println!("=== S: {} ===", s);
    for patt in &patterns {
        println!("Found pattern: {}", print_pattern(patt));
    }
    let res = patterns.iter().map(|p| p.len()).min().unwrap_or(0);
    println!("=!= S: {} === RES: {} ===", s, res);
    res
}

fn fits(pattern: &Vec<Bar>, s: &Vec<char>, at: usize) -> Option<Vec<Bar>> {
    if pattern.len() == 0 {
        return None;
    }
    let mut revised = pattern.clone(); //?r
    let mut patt_i = 0;
    for i in 0..at + 1 {
        match revised[patt_i] {
            Bar::Color(col) => {
                if s[i] != '?' && col != s[i] {
                    return None;
                }
            }
            Bar::Variable(vi) => {
                // println!(
                //     "Found variable {} at {} in the pattern. Our current friend is {}",
                //     vi, patt_i, s[i]
                // );
                if s[i] != '?' {
                    for j in 0..revised.len() {
                        if revised[j] == Bar::Variable(vi) {
                            revised[j] = Bar::Color(s[i]);
                        }
                    }
                }
            }
        }
        patt_i += 1;
        if patt_i >= pattern.len() {
            patt_i = 0;
        }
    }
    Some(revised)
}

// 7913 too low!
