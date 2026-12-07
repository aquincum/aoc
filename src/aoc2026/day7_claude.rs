use crate::common::day::{Day, Question};
use itertools::Itertools;
use std::collections::HashMap;
use std::str::FromStr;

// Same idea as claude_solutions/aoc2026_day7.py:
// every line is an equation, and x and y don't mix, so we solve them together.
//   N is at x,y          ->  1*N              = (x, y)
//   N is +dx,+dy from M  ->  1*N - 1*M        = (dx, dy)
//   N is between A and B ->  2*N - 1*A - 1*B  = (0, 0)
//
// Solving clue by clue gets stuck: X only shows up in
//   WGD is between X and TDWW
//   WGD is between TDWW and RHD
// and WGD, TDWW are never known. Put together: (X+TDWW)/2 = (TDWW+RHD)/2, so X = RHD.
// Gaussian elimination finds this kind of combining for us, so that's what we do.

pub struct Day7Claude {}

impl Day for Day7Claude {
    fn question(&self, input: &str, question: Question) {
        let mut equations: Vec<Equation> = vec![];
        for line in input.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let equation: Result<Equation, String> = line.parse();
            match equation {
                Ok(e) => equations.push(e),
                Err(s) => {
                    println!("Parsing error: {}", s);
                    return;
                }
            }
        }
        println!("Read {} equations", equations.len());

        let pivots = solve(equations);
        println!("Got {} pivot rows", pivots.len());

        let name = match question {
            Question::First => "SHOVEL",
            Question::Second => "X",
        };
        match locate(&pivots, name) {
            Some((x, y)) => println!("{:?}: {} is at {},{}", question, name, x, y),
            None => println!("{:?}: {} is not determined by the clues :(", question, name),
        }

        let mut known = 0;
        for (_, row) in &pivots {
            if row.coefs.len() == 1 {
                known += 1;
            }
        }
        println!("We know the location of {} objects", known);
    }

    fn test_data(&self) -> String {
        "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
            .to_string()
    }
}

// ---------- a tiny fraction type, because between divides by 2 ----------

fn gcd(a: i128, b: i128) -> i128 {
    let mut a = a.abs();
    let mut b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Frac {
    num: i128,
    den: i128, // always > 0
}

impl Frac {
    fn new(num: i128, den: i128) -> Frac {
        if den == 0 {
            panic!("division by zero in Frac");
        }
        let mut num = num;
        let mut den = den;
        if den < 0 {
            num = -num;
            den = -den;
        }
        let g = gcd(num, den);
        if g > 1 {
            num = num / g;
            den = den / g;
        }
        Frac { num, den }
    }
    fn int(n: i128) -> Frac {
        Frac::new(n, 1)
    }
    fn is_zero(&self) -> bool {
        self.num == 0
    }
    fn add(self, other: Frac) -> Frac {
        Frac::new(self.num * other.den + other.num * self.den, self.den * other.den)
    }
    fn sub(self, other: Frac) -> Frac {
        Frac::new(self.num * other.den - other.num * self.den, self.den * other.den)
    }
    fn mul(self, other: Frac) -> Frac {
        Frac::new(self.num * other.num, self.den * other.den)
    }
    fn div(self, other: Frac) -> Frac {
        Frac::new(self.num * other.den, self.den * other.num)
    }
}

impl std::fmt::Display for Frac {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

// ---------- one equation: sum of coef*name = (x, y) ----------

#[derive(Debug, Clone)]
struct Equation {
    coefs: HashMap<String, Frac>,
    x: Frac,
    y: Frac,
}

impl Equation {
    fn add_coef(&mut self, name: &str, value: Frac) {
        let old = match self.coefs.get(name) {
            Some(v) => *v,
            None => Frac::int(0),
        };
        let new = old.add(value);
        if new.is_zero() {
            self.coefs.remove(name);
        } else {
            self.coefs.insert(name.to_string(), new);
        }
    }

    // self = self - factor * other
    fn subtract_times(&mut self, factor: Frac, other: &Equation) {
        for (name, value) in &other.coefs {
            let minus = Frac::int(0).sub(factor.mul(*value));
            self.add_coef(name, minus);
        }
        self.x = self.x.sub(factor.mul(other.x));
        self.y = self.y.sub(factor.mul(other.y));
    }

    // divide everything so that `name` has coefficient 1
    fn normalize(&mut self, name: &str) {
        let c = *self.coefs.get(name).unwrap();
        let mut new_coefs = HashMap::new();
        for (n, v) in &self.coefs {
            new_coefs.insert(n.clone(), v.div(c));
        }
        self.coefs = new_coefs;
        self.x = self.x.div(c);
        self.y = self.y.div(c);
    }
}

impl FromStr for Equation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: (&str, &str) = s
            .splitn(2, " is ")
            .collect_tuple()
            .ok_or(format!("Invalid line: {}", s))?;
        let name = parts.0;
        let rest = parts.1;
        let mut equation = Equation {
            coefs: HashMap::new(),
            x: Frac::int(0),
            y: Frac::int(0),
        };

        if let Some(coords) = rest.strip_prefix("at ") {
            // N = (x, y)
            let (x, y): (i128, i128) = coords
                .split(",")
                .map(|c| c.parse().unwrap())
                .collect_tuple()
                .ok_or(format!("Invalid coords: {}", s))?;
            equation.add_coef(name, Frac::int(1));
            equation.x = Frac::int(x);
            equation.y = Frac::int(y);
        } else if let Some(neighbors) = rest.strip_prefix("between ") {
            // 2N - A - B = 0
            let (a, b): (&str, &str) = neighbors
                .split(" and ")
                .collect_tuple()
                .ok_or(format!("Invalid between: {}", s))?;
            equation.add_coef(name, Frac::int(2));
            equation.add_coef(a, Frac::int(-1));
            equation.add_coef(b, Frac::int(-1));
        } else {
            // N - M = (dx, dy)
            let (offset, from): (&str, &str) = rest
                .split(" from ")
                .collect_tuple()
                .ok_or(format!("Invalid from: {}", s))?;
            let (dx, dy): (i128, i128) = offset
                .split(",")
                .map(|c| c.trim_start_matches('+').parse().unwrap())
                .collect_tuple()
                .ok_or(format!("Invalid offset: {}", s))?;
            equation.add_coef(name, Frac::int(1));
            equation.add_coef(from, Frac::int(-1));
            equation.x = Frac::int(dx);
            equation.y = Frac::int(dy);
        }
        Ok(equation)
    }
}

// ---------- Gauss-Jordan elimination ----------
// pivots: name -> the equation where that name has coefficient 1
// and no other pivot name appears. If a pivot row has only its own name
// left in it, we know where that object is.

fn solve(equations: Vec<Equation>) -> HashMap<String, Equation> {
    let mut pivots: HashMap<String, Equation> = HashMap::new();

    for equation in equations {
        let mut row = equation.clone();

        // 1. kick out every name that already has a pivot row
        loop {
            let mut found: Option<String> = None;
            for name in row.coefs.keys() {
                if pivots.contains_key(name) {
                    found = Some(name.clone());
                    break;
                }
            }
            match found {
                None => break,
                Some(name) => {
                    let factor = *row.coefs.get(&name).unwrap();
                    let pivot_row = pivots.get(&name).unwrap();
                    row.subtract_times(factor, pivot_row);
                }
            }
        }

        // 2. nothing left? then the clue was redundant (or contradicting)
        if row.coefs.is_empty() {
            if !row.x.is_zero() || !row.y.is_zero() {
                println!("Uh oh, contradicting clue: {:?}", equation);
            }
            continue;
        }

        // 3. pick a name to be the new pivot (smallest name, so it's deterministic)
        let new_pivot = row.coefs.keys().sorted().next().unwrap().clone();
        row.normalize(&new_pivot);

        // 4. remove the new pivot name from every older pivot row
        let pivot_names: Vec<String> = pivots.keys().cloned().collect();
        for pname in pivot_names {
            let old_row = pivots.get_mut(&pname).unwrap();
            if let Some(factor) = old_row.coefs.get(&new_pivot).cloned() {
                old_row.subtract_times(factor, &row);
            }
        }

        pivots.insert(new_pivot, row);
    }
    pivots
}

fn locate(pivots: &HashMap<String, Equation>, name: &str) -> Option<(Frac, Frac)> {
    let row = pivots.get(name)?;
    if row.coefs.len() != 1 {
        // still depends on some unknown object
        return None;
    }
    Some((row.x, row.y))
}
