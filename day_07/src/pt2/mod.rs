use std::collections::{HashMap, HashSet, VecDeque};

use crate::pt2::Steps::ForBetween;

#[derive(Debug, PartialEq, Eq, Clone)]
enum Steps {
    Absolute(i32, i32),
    Relative(String, i32, i32),
    Between(String, String),
    ForBetween(String, String), // like a is connected to b and c, so ForBetween has b => (a, c) and c => (a, b)
}

#[derive(Debug)]
struct Graph {
    map: HashMap<String, Vec<Steps>>,
}

impl Graph {
    fn from(instructions: &Vec<&str>) -> Self {
        let mut map = HashMap::new();
        for instruction in instructions {
            let parts: Vec<&str> = instruction.split(" ").collect();
            let id = parts[0].to_string();

            let step = if instruction.contains("is at") {
                let (x, y) = parts[3].split_once(",").unwrap();
                Steps::Absolute(x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap())
            } else if instruction.contains("is between") {
                let from = parts[3];
                let to = parts[5];
                Steps::Between(from.into(), to.into())
            } else {
                let (x, y) = parts[2].split_once(",").unwrap();
                let from = parts[4];
                Steps::Relative(
                    from.into(),
                    x.parse::<i32>().unwrap(),
                    y.parse::<i32>().unwrap(),
                )
            };

            match &step {
                Steps::Absolute(_, _) => {}
                Steps::Relative(a, x, y) => {
                    let m = map.entry(a.clone()).or_insert(vec![]);
                    m.push(Steps::Relative(id.clone(), x * -1, y * -1));
                }
                Steps::Between(a, b) => {
                    let m1 = map.entry(a.clone()).or_insert(vec![]);
                    m1.push(ForBetween(id.clone(), b.clone()));
                    let m2 = map.entry(b.clone()).or_insert(vec![]);
                    m2.push(ForBetween(id.clone(), a.clone()));
                }
                Steps::ForBetween(_, _) => {} // cannot happen here
            }

            let m = map.entry(id).or_insert(vec![]);
            m.push(step);
        }

        Self { map }
    }

    fn absolutes(&self) -> Vec<String> {
        self.map
            .iter()
            .filter(|(_, v)| {
                v.iter().any(|a| match a {
                    Steps::Absolute(_, _) => true,
                    _ => false,
                })
            })
            .map(|(k, _)| k.clone())
            .collect()
    }

    fn path(&self, start: &String, goal: &str) -> Result<Vec<String>, ()> {
        let mut queue = VecDeque::from([start]);
        let mut visited = HashSet::from([start]);
        let mut paths: HashMap<&String, &String> = HashMap::new();

        while let Some(curr) = queue.pop_front() {
            let Some(connected) = self.map.get(curr) else {
                continue;
            };

            if curr == goal {
                let mut path = vec![curr.clone()];
                let mut cur = curr;
                while let Some(&prev) = paths.get(&cur) {
                    path.push(prev.clone());
                    cur = prev;
                }
                path.reverse();
                return Ok(path);
            }

            for c in connected {
                match c {
                    Steps::Absolute(_, _) => continue,
                    Steps::Relative(a, _, _) => {
                        if visited.insert(a) {
                            queue.push_back(a);
                            paths.insert(a, curr);
                        }
                    }
                    Steps::Between(a, b) => {
                        if visited.insert(a) {
                            queue.push_back(a);
                            paths.insert(a, curr);
                        }

                        if visited.insert(b) {
                            queue.push_back(b);
                            paths.insert(b, curr);
                        }
                    }
                    ForBetween(middle, _) => {
                        if visited.insert(middle) {
                            queue.push_back(middle);
                            paths.insert(middle, curr);
                        }
                    }
                }
            }
        }

        Err(())
    }
}

fn iterate(current: &Steps, map: &Vec<(&str, Steps)>) -> Result<(i32, i32), ()> {
    //     println!(">>> {:?}", current);
    //     match current {
    //         Steps::Absolute(x, y) => Ok((*x, *y)),
    //         Steps::Relative(id, dx, dy) => {
    //             for n in map.iter().filter(|i| i.0 == id) {
    //                 println!(">>>>> check {} ", n.0);
    //                 match iterate(&n.1, map).map(|r| (r.0 + dx, r.1 + dy)) {
    //                     Ok(res) => {
    //                         println!(">>>> {} at {:?}", n.0, res);
    //                         return Ok(res);
    //                     }
    //                     Err(()) => continue,
    //                 }
    //             }
    //
    //             println!(">>>> no position found for {}", id);
    //             Err(())
    //         }
    //         Steps::Between(a, b) => {
    //             let mut option_a = None;
    //             for n in map.iter().filter(|i| i.0 == a) {
    //                 println!(">>>>> check {} ", n.0);
    //                 match iterate(&n.1, map) {
    //                     Ok(res) => {
    //                         option_a = Some(res);
    //                         break;
    //                     }
    //                     Err(()) => continue,
    //                 };
    //             }
    //             let mut option_b = None;
    //             for n in map.iter().filter(|i| i.0 == b) {
    //                 println!(">>>>> check {} ", n.0);
    //                 match iterate(&n.1, map) {
    //                     Ok(res) => {
    //                         option_b = Some(res);
    //                         break;
    //                     }
    //                     Err(()) => continue,
    //                 };
    //             }
    //
    //             println!(">>>> {} at {:?}", a, option_a);
    //             println!(">>>> {} at {:?}", b, option_b);
    //
    //             let Some(other_a) = option_a else {
    //                 return Err(());
    //             };
    //             let Some(other_b) = option_b else {
    //                 return Err(());
    //             };
    //
    //             let dx = i32::abs(other_a.0 - other_b.0) / 2;
    //             let dy = i32::abs(other_a.1 - other_b.1) / 2;
    //
    //             let minx = i32::min(other_a.0, other_b.0);
    //             let miny = i32::min(other_a.1, other_b.1);
    //
    //             Ok((minx + dx, miny + dy))
    //         }
    //     }
    Err(())
}

pub fn solve(instructions: Vec<&str>) -> Result<(i32, i32), ()> {
    let graph = Graph::from(&instructions);
    let abs = graph.absolutes();
    for a in &abs {
        let path = match graph.path(&a, "X") {
            Ok(path) => path,
            Err(_) => continue,
        };
        println!(">>> {:?}", path);

        for p in &path[1..] {
            for a1 in &abs {
                let subpath = match graph.path(&a1, p) {
                    Ok(sub) => sub,
                    Err(_) => continue,
                };

                println!(">>>> {:?}", subpath);
            }
        }
    }

    Err(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(instructions = {
        vec![
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B"
        ]
    }, position = {
        (10185,13797)
    })]
    fn validate(instructions: Vec<&str>, position: (i32, i32)) {
        let traveled = match solve(instructions) {
            Ok(t) => t,
            Err(()) => (i32::MAX, i32::MAX),
        };
        assert_eq!(
            traveled.0, position.0,
            "expcted x at {} but was at {}",
            position.0, traveled.0
        );
        assert_eq!(
            traveled.1, position.1,
            "expcted y at {} but was at {}",
            position.1, traveled.1
        );
    }
}
