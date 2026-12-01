use crate::common::day::{Day, Question};
use std::collections::{HashMap, HashSet, VecDeque};
use std::str::FromStr;

pub struct Day11;

impl Day for Day11 {
    fn question(&self, input: &str, question: Question) {
        let map = build_map(input);
        if let Err(e) = map {
            println!("Error {}", e);
            return;
        }
        let map = map.unwrap();
        // let result = solve_q1(map);
        let result = solve_q2(map);
        println!("{}", result);
    }

    fn test_data(&self) -> String {
        "svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out"
            .to_string()
        //         "aaa: you hhh
        // you: bbb ccc
        // bbb: ddd eee
        // ccc: ddd eee fff
        // ddd: ggg
        // eee: out
        // fff: out
        // ggg: out
        // hhh: ccc fff iii
        // iii: out"
        //             .to_string() Q1
    }
}

struct Node {
    name: String,
    outputs: Vec<String>,
}

impl FromStr for Node {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split(": ");
        let name = parts.next().ok_or("No name")?.to_string();
        let outputs = parts
            .next()
            .ok_or("No outputs")?
            .split(' ')
            .map(|s| s.to_string())
            .collect();
        Ok(Node { name, outputs })
    }
}

fn build_map(input: &str) -> Result<HashMap<String, Node>, String> {
    let mut map = HashMap::new();
    for line in input.lines() {
        let node: Node = line.parse()?;
        map.insert(node.name.clone(), node);
    }
    Ok(map)
}

fn solve_q1(map: HashMap<String, Node>) -> usize {
    let mut work_queue: VecDeque<(String, usize)> = VecDeque::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    counts.insert("you".to_string(), 0);
    work_queue.push_front(("you".to_string(), 0));
    let mut outs = 0usize;
    while let Some((node_name, count)) = work_queue.pop_front() {
        let node = map.get(&node_name);
        if node.is_none() {
            continue;
        }
        let node = node.unwrap();
        for link in node.outputs.iter() {
            if link == "out" {
                outs += 1;
            } else {
                let ctsofar = counts.entry(link.clone()).or_insert(0);
                *ctsofar += 1;
                work_queue.push_back((link.clone(), *ctsofar));
            }
        }
    }
    outs
}

fn solve_q2(map: HashMap<String, Node>) -> usize {
    let mut work_queue: VecDeque<(String, bool, bool, HashSet<String>)> = VecDeque::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    counts.insert("svr".to_string(), 0);
    work_queue.push_front((
        "svr".to_string(),
        false,
        false,
        HashSet::from(["svr".to_string()]),
    ));
    let mut outs = 0usize;
    while let Some((node_name, dac, fft, visited)) = work_queue.pop_front() {
        let node = map.get(&node_name);
        if node.is_none() {
            continue;
        }
        let node = node.unwrap();
        for link in node.outputs.iter() {
            let isdac = link == "dac";
            let isfft = link == "fft";
            if link == "out" && dac && fft {
                outs += 1;
            } else {
                if !visited.contains(link) {
                    let mut visited = visited.clone();
                    visited.insert(link.clone());
                    let ctsofar = counts.entry(link.clone()).or_insert(0);
                    *ctsofar += 1;
                    work_queue.push_back((link.clone(), dac || isdac, fft || isfft, visited));
                }
            }
        }
    }
    outs
}
