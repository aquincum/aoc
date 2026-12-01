use crate::common::day::{Day, Question};
use bit_vec::BitVec;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::{Debug, Formatter};
use std::str::FromStr;

pub struct Day10;

impl Day for Day10 {
    fn question(&self, input: &str, question: Question) {
        match q1(input) {
            Ok(n) => println!("Q1: {}", n),
            Err(e) => println!("Q1 error: {}", e),
        }
    }
    fn test_data(&self) -> String {
        String::from(
            "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}",
        )
    }
}

struct Problem {
    goal: BitVec,
    buttons: Vec<Button>,
    joltage: String,
}

struct Button(HashSet<usize>);

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_start_matches('(').trim_end_matches(')');
        let hs = s
            .split(',')
            .map(|n| n.parse::<usize>().map_err(|e| e.to_string()))
            .collect::<Result<HashSet<_>, _>>()?;
        Ok(Button(hs))
    }
}

impl FromStr for Problem {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split_whitespace();
        let first = parts.next().ok_or("No first")?;
        let goal = first
            .trim_start_matches('[')
            .trim_end_matches(']')
            .chars()
            .map(|c| c == '#')
            .collect();
        let buttons = parts
            .take_while(|p| p.starts_with('('))
            .map(Button::from_str)
            .collect::<Result<Vec<_>, _>>()?;
        let joltage = s
            .split_whitespace()
            .rev()
            .next()
            .ok_or("No joltage")?
            .to_string();
        Ok(Problem {
            goal,
            buttons,
            joltage,
        })
    }
}

struct State {
    transitions: HashMap<usize, BitVec>,
    presses: usize,
}

struct Machine {
    states: HashMap<BitVec, State>,
}

fn build_machine(problem: &Problem) -> Machine {
    let mut states: HashMap<BitVec, State> = HashMap::new();
    let n = problem.goal.len();
    let mut todo = VecDeque::new();
    todo.push_back((BitVec::from_elem(n, false), 0usize));
    'top: while let Some((lights, presses)) = todo.pop_front() {
        if let Some(l) = states.get(&lights) {
            if l.presses < presses {
                continue 'top;
            }
        }
        let mut transitions = HashMap::new();
        for (i, button) in problem.buttons.iter().enumerate() {
            let mut new_lights = lights.clone();
            for &n in button.0.iter() {
                new_lights.set(
                    n,
                    if new_lights.get(n).unwrap() {
                        false
                    } else {
                        true
                    },
                );
            }
            // if states.get(&new_lights).is_none() {
            //     todo.push_back((new_lights.clone(), presses + 1));
            // }
            match states.get(&new_lights) {
                None => todo.push_front((new_lights.clone(), presses + 1)),
                Some(s) => {
                    if s.presses > presses + 1 {
                        todo.push_front((new_lights.clone(), presses + 1));
                    }
                }
            }
            transitions.insert(i, new_lights);
        }
        states.insert(
            lights,
            State {
                transitions,
                presses: presses,
            },
        );
    }
    Machine { states }
}

impl Problem {
    fn solve(&self) -> Option<usize> {
        let machine = build_machine(self);
        println!("Machine: {:?}", machine);
        let state = machine.states.get(&self.goal);
        state.map(|s| s.presses)
    }
}

impl Debug for Machine {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("Machine == \n");
        for (lamps, state) in self.states.iter() {
            let bb = format_lamps(lamps);
            f.write_str(format!("{} {}\n", bb, state.presses).as_str());
        }
        Ok(())
    }
}

fn format_lamps(lamps: &BitVec) -> String {
    lamps
        .iter()
        .map(|b| if b { '#' } else { '.' })
        .collect::<String>()
}

fn q1(input: &str) -> Result<usize, String> {
    let problems = input
        .lines()
        .map(Problem::from_str)
        .collect::<Result<Vec<_>, _>>()?;
    let n = problems.len();
    let mut ans = 0usize;
    for (i, problem) in problems.iter().enumerate() {
        let solution = problem
            .solve()
            .ok_or(format!("No solution for problem {}", i))?;
        println!("Problem {}: {}", i, solution);
        ans += solution;
    }
    Ok(ans)
}
