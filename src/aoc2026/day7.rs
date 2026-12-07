use crate::common::day::{Day, Question};
use itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};
use std::mem::take;
use std::str::FromStr;

pub struct Day7 {}

impl Day for Day7 {
    fn question(&self, input: &str, question: Question) {
        let lines: Result<Vec<Object>, String> = input.lines().map(|s| s.parse()).collect();
        if let Err(s) = &lines {
            println!("Parsing error: {}", s);
        }
        let objects = lines.unwrap();
        let mut object_map = build_object_map(objects);
        let mut changed = true;
        // while object_map.get("SHOVEL").unwrap().loc.is_none() {
        while changed {
            let new_assignments = object_map
                .iter()
                .flat_map(|(name, o)| o.statements.iter().map(move |s| (o.clone(), s.clone())))
                .filter_map(|(o, statement)| {
                    let name = o.name.clone();
                    if let Some((x, y)) = o.loc {
                        match statement {
                            Statement::From(a, dx, dy) => {
                                // println!("{} eselyes", a);
                                // println!("{} letezik? {}", a, object_map.get(a).is_some());
                                // println!(
                                //     "{} nullas? {}",
                                //     a,
                                //     object_map.get(a).map(|o2| o2.loc).unwrap_or(None).is_none()
                                // );
                                if object_map.get(&a).map(|o2| o2.loc).unwrap_or(None).is_none() {
                                    println!("HAPP");
                                    return Some((a.clone(), x - dx, y - dy));
                                }
                            }
                            Statement::Between(a, b) => {
                                println!("Between {} and {}", a, b);
                                if let Some((ax, ay)) =
                                    object_map.get(&a).map(|o2| o2.loc).unwrap_or(None)
                                {
                                    println!("HOOOOOP!!! HOOOOP!!!! {} {} :  {}", name, a, b);
                                    if object_map
                                        .get(&b)
                                        .map(|o2| o2.loc)
                                        .unwrap_or(None)
                                        .is_none()
                                    {
                                        println!("HAPP2");
                                        return Some((b.clone(), x - (ax - x), y - (ay - y)));
                                    }
                                }
                                if let Some((bx, by)) =
                                    object_map.get(&b).map(|o2| o2.loc).unwrap_or(None)
                                {
                                    if object_map
                                        .get(&a)
                                        .map(|o2| o2.loc)
                                        .unwrap_or(None)
                                        .is_none()
                                    {
                                        println!("HAPP3");
                                        return Some((a.clone(), x - (bx - x), y - (by - y)));
                                    }
                                }
                            }
                            _ => {}
                        }
                        return None;
                    }
                    match statement {
                        Statement::From(whom, x, y) => {
                            if let Some((who_x, who_y)) =
                                object_map.get(&whom).map(|o2| o2.loc).unwrap_or(None)
                            {
                                Some((name.clone(), who_x + x, who_y + y))
                            } else {
                                None
                            }
                        }
                        Statement::Between(a, b) => {
                            if let Some((a_x, a_y)) =
                                object_map.get(&a).map(|o2| o2.loc).unwrap_or(None)
                            {
                                if let Some((b_x, b_y)) =
                                    object_map.get(&b).map(|o2| o2.loc).unwrap_or(None)
                                {
                                    Some((name.clone(), (a_x + b_x) / 2, (a_y + b_y) / 2))
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        }
                        _ => None,
                    }
                })
                .collect_vec();
            changed = new_assignments.len() > 0;
            for (name, x, y) in new_assignments {
                object_map
                    .entry(name.clone())
                    .and_modify(|e| e.loc = Some((x, y)))
                    .or_insert(Object {
                        name,
                        loc: Some((x, y)),
                        statements: vec![],
                    });
            }
        }
        let shovel = object_map.get("SHOVEL").unwrap();
        println!("Q1: {},{}", shovel.loc.unwrap().0, shovel.loc.unwrap().1);
        // let x = object_map.get("X").unwrap();
        // println!("Q2: {},{}", x.loc.unwrap().0, x.loc.unwrap().1);

        for o in object_map.iter().sorted_by_key(|(n, _)| n.clone()) {
            println!("Loc of {}: {:?}", o.0, o.1.loc);
        }
        println!(
            "Volt {} ures",
            object_map.iter().filter(|(_, o)| o.loc.is_none()).count()
        );

        // WGD is between X and TDWW
        let mut tasks = HashSet::new();
        tasks.insert((
            "WGD".to_string(),
            Statement::Between("X".to_string(), "TDWW".to_string()),
        ));
        let mut last_unknown = usize::MAX;
        while !tasks.is_empty() {
            let mut new_tasks = HashSet::new();
            let mut to_remove = HashSet::new();
            for task in &tasks {
                if let (a, Statement::Between(b, c)) = task.clone() {
                    let loc0 = object_map.get(&a).map(|o| o.loc).unwrap_or(None);
                    let loc1 = object_map.get(&b).map(|o| o.loc).unwrap_or(None);
                    let loc2 = object_map.get(&c).map(|o| o.loc).unwrap_or(None);
                    // println!("{:?} {:?} {:?}", a, b, c);
                    if loc1.is_some() && loc2.is_some() {
                        let new_loc = (
                            (loc1.unwrap().0 + loc2.unwrap().0) / 2,
                            (loc1.unwrap().1 + loc2.unwrap().1) / 2,
                        );
                        object_map
                            .entry(a.clone())
                            .and_modify(|o| o.loc = Some(new_loc))
                            .or_insert(Object {
                                name: a.clone(),
                                loc: Some(new_loc),
                                statements: vec![],
                            });
                        to_remove.insert(task.clone());
                    } else if loc0.is_some() && loc2.is_some() {
                        let new_loc = (
                            loc0.unwrap().0 - (loc2.unwrap().0 - loc0.unwrap().0),
                            loc0.unwrap().1 - (loc2.unwrap().1 - loc0.unwrap().1),
                        );
                        changed = true;
                        object_map
                            .entry(b.clone())
                            .and_modify(|o| o.loc = Some(new_loc))
                            .or_insert(Object {
                                name: b.clone(),
                                loc: Some(new_loc),
                                statements: vec![],
                            });
                        to_remove.insert(task.clone());
                    } else if loc0.is_some() && loc1.is_some() {
                        let new_loc = (
                            loc0.unwrap().0 - (loc1.unwrap().0 - loc0.unwrap().0),
                            loc0.unwrap().1 - (loc1.unwrap().1 - loc0.unwrap().1),
                        );
                        object_map
                            .entry(c.clone())
                            .and_modify(|o| o.loc = Some(new_loc))
                            .or_insert(Object {
                                name: c.clone(),
                                loc: Some(new_loc),
                                statements: vec![],
                            });
                        to_remove.insert(task.clone());
                    } else {
                        if let Some(x) = object_map.get(&b) {
                            x.statements.iter().for_each(|statement| {
                                new_tasks.insert((b.clone(), statement.clone()));
                            })
                        }
                        if let Some(x) = object_map.get(&c) {
                            x.statements.iter().for_each(|statement| {
                                new_tasks.insert((c.clone(), statement.clone()));
                            })
                        }
                        for (sn, so) in &object_map {
                            Self::handle_other_participants(
                                &mut new_tasks,
                                a.clone(),
                                b.clone(),
                                c.clone(),
                                sn,
                                &so,
                            );
                        }
                    }
                } else if let (a, Statement::From(b, dx, dy)) = task.clone() {
                    let loc0 = object_map.get(&a).map(|o| o.loc).unwrap_or(None);
                    let loc1 = object_map.get(&b).map(|o| o.loc).unwrap_or(None);
                    if loc1.is_some() {
                        let new_loc = (loc1.unwrap().0 + dx, loc1.unwrap().1 + dy);
                        object_map
                            .entry(a.clone())
                            .and_modify(|o| o.loc = Some(new_loc))
                            .or_insert(Object {
                                name: a.clone(),
                                loc: Some(new_loc),
                                statements: vec![],
                            });
                        to_remove.insert(task.clone());
                    } else if loc0.is_some() {
                        let new_loc = (loc0.unwrap().0 - dx, loc0.unwrap().1 - dy);
                        object_map
                            .entry(b.clone())
                            .and_modify(|o| o.loc = Some(new_loc))
                            .or_insert(Object {
                                name: b.clone(),
                                loc: Some(new_loc),
                                statements: vec![],
                            });
                        to_remove.insert(task.clone());
                    } else {
                        if let Some(x) = object_map.get(&b) {
                            x.statements.iter().for_each(|statement| {
                                new_tasks.insert((b.clone(), statement.clone()));
                            })
                        }
                        for (sn, so) in &object_map {
                            Self::handle_other_participants(
                                &mut new_tasks,
                                a.clone(),
                                b.clone(),
                                "hinnye ez nonszensz".to_string(),
                                sn,
                                &so,
                            );
                        }
                    }
                }
            }
            println!(
                "~~ {} ~~ {} SSSS {}",
                new_tasks.len(),
                to_remove.len(),
                tasks.len()
            );
            if new_tasks.len() == 0 && to_remove.len() == 0 {
                break;
            }
            let tasks_before = tasks.clone();
            let unknown_before = object_map.iter().filter(|(_, o)| o.loc.is_none()).count();
            for tr in to_remove {
                tasks.remove(&tr);
            }
            for nt in new_tasks {
                tasks.insert(nt);
            }
            // nothing moved: same tasks as last round and no new locations, we're stuck
            if tasks == tasks_before && unknown_before == last_unknown {
                println!("Stuck, giving up");
                break;
            }
            last_unknown = unknown_before;
        }
        for o in object_map.iter().sorted_by_key(|(n, _)| n.clone()) {
            println!("Loc of {}: {:?}", o.0, o.1.loc);
        }
        println!(
            "Volt {} ures",
            object_map.iter().filter(|(_, o)| o.loc.is_none()).count()
        )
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

impl Day7 {
    fn handle_other_participants(
        mut new_tasks: &mut HashSet<(String, Statement)>,
        a: String,
        b: String,
        c: String,
        sn: &String,
        so: &&Object,
    ) {
        let mut addme = false;
        for statement in &so.statements {
            if let Statement::Between(sa, sb) = statement.clone() {
                if a == sa || a == sb || sa == b || sb == b || sa == c || sb == c {
                    addme = true;
                    break;
                }
            } else if let Statement::From(sd, _, _) = statement.clone() {
                if sd == a || sd == b || sd == c {
                    addme = true;
                    break;
                }
            }
        }
        if addme {
            so.statements.iter().for_each(|statement| {
                new_tasks.insert((sn.clone(), statement.clone()));
            });
        }
    }
}

#[derive(Debug, Eq, PartialEq, Clone, Hash)]
enum Statement {
    At(isize, isize),
    From(String, isize, isize),
    Between(String, String),
    None,
}

#[derive(Debug)]
struct Object {
    name: String,
    loc: Option<(isize, isize)>,
    statements: Vec<Statement>,
}

impl FromStr for Object {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts: (&str, &str) = s
            .split(" is ")
            .collect_tuple()
            .ok_or(format!("Invalid object: {}", s))?;
        let name = parts.0.to_string();
        let first = parts
            .1
            .split(" ")
            .nth(0)
            .ok_or(format!("Invalid object: {}", s))?;
        let statement = match first {
            "at" => {
                let coords: (isize, isize) = parts
                    .1
                    .strip_prefix("at ")
                    .unwrap()
                    .split(",")
                    .map(|s| s.parse().unwrap())
                    .collect_tuple()
                    .ok_or(format!("Invalid object: {}", s))?;
                Statement::At(coords.0, coords.1)
            }
            "between" => {
                let neighbors: (&str, &str) = parts
                    .1
                    .strip_prefix("between ")
                    .unwrap()
                    .split(" and ")
                    .collect_tuple()
                    .ok_or(format!("Invalid object: {}", s))?;
                Statement::Between(neighbors.0.to_string(), neighbors.1.to_string())
            }
            s => {
                let subparts: (&str, &str) = parts
                    .1
                    .split(" from ")
                    .collect_tuple()
                    .ok_or(format!("heh {}", s))?;
                let from = subparts.1.to_string();
                let coords: (isize, isize) = subparts
                    .0
                    .split(",")
                    .map(|s| s.parse().unwrap())
                    .collect_tuple()
                    .ok_or(format!("Invalid object: {}", s))?;
                Statement::From(from, coords.0, coords.1)
            }
        };
        let loc = match statement {
            Statement::At(x, y) => Some((x, y)),
            _ => None,
        };
        Ok(Self {
            name,
            loc,
            statements: vec![statement],
        })
    }
}

fn build_object_map(objects: Vec<Object>) -> HashMap<String, Object> {
    objects.into_iter().fold(HashMap::new(), |mut map, o| {
        if map.contains_key(&o.name) {
            map.get_mut(&o.name)
                .unwrap()
                .statements
                .push(o.statements[0].clone());
        } else {
            map.insert(o.name.clone(), o);
        }
        map
    })
}
