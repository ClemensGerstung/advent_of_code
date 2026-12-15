use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Vec2D {
    x: i32,
    y: i32,
}

impl Vec2D {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

pub fn solve(ids: Vec<&str>) -> Result<&str, ()> {
    let mut map = HashMap::<&str, HashSet<&str>>::new();

    for s in ids {
        let (id, rest) = s.split_once('-').unwrap();

        for p in rest.split(",") {
            map.entry(id).or_default().insert(p);
            map.entry(p).or_default().insert(id);
        }
    }

    let middle = vec!["1", "2", "3"];

    let mut points = HashMap::new();

    for m in &middle {
        let mut queue = VecDeque::from([m]);
        let mut visited = HashSet::from([m]);
        let mut paths: HashMap<&str, &str> = HashMap::new();
        let mut found = vec![];

        while let Some(curr) = queue.pop_front() {
            let Some(connected) = map.get(curr) else {
                continue;
            };

            if *curr == "2026" {
                let mut path = vec![*curr];
                let mut cur = *curr;
                while let Some(&prev) = paths.get(cur) {
                    path.push(prev);
                    cur = prev;
                }
                path.reverse();
                println!(">>> {:?} {}", path, path.len());
                let len = (path.len() - 1) as i32;
                found.push(path);

                let (rx, ry) = match *m {
                    "1" => (47, 30),
                    "2" => (29, 59),
                    "3" => (56, 35),
                    _ => continue,
                };

                let mut local_points = HashSet::new();
                for d in 0..len {
                    let p = vec![
                        Vec2D::new(rx + len - d, ry + d),
                        Vec2D::new(rx - d, ry + len - d),
                        Vec2D::new(rx + d, ry - len + d),
                        Vec2D::new(rx - len + d, ry - d),
                    ];

                    for pi in p {
                        local_points.insert(pi.clone());
                    }
                }

                for p in local_points {
                    let c = points.entry(p.clone()).or_insert(0);
                    *c += 1;
                    if *c > 1 {
                        println!(">>> found possible coordinate {:?}", p);
                    }
                }
            }

            for c in connected {
                if visited.insert(c) {
                    queue.push_back(c);
                    paths.insert(c, curr);
                }
            }
        }
    }

    // somehow this yields four points which are valid
    // I checked with desmos and all four points are on a diagonal line
    // which covers the possiblities where the unknown point 2026 may lay.
    // but only one of them is the right answer, do not fully understand yet
    // what's the problem with this solution and why I get all four.
    println!(
        ">>> {:?}",
        points.iter().filter(|(_, v)| **v > 2).collect::<Vec<_>>()
    );

    Err(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(ids = {
        vec!["7-8","6-9,8","1-4,6","5-7,6,2","9-2,4","3-1","8-3"]
    }, middle = {
        "6"
    })]
    fn validate(ids: Vec<&str>, middle: &str) {
        let Ok(id) = solve(ids) else {
            assert!(false);
            return;
        };
        assert_eq!(id, middle);
    }
}
