use std::collections::{HashMap, HashSet, VecDeque};

pub fn solve(ids: Vec<&str>) -> Result<&str, ()> {
    let mut map = HashMap::<&str, HashSet<&str>>::new();

    for s in ids {
        let (id, rest) = s.split_once('-').unwrap();

        for p in rest.split(",") {
            map.entry(id).or_default().insert(p);
            map.entry(p).or_default().insert(id);
        }
    }

    let middle: Vec<_> = map
        .iter()
        .filter(|(_, v)| v.len() == 4)
        .map(|(k, _)| *k)
        .collect();

    for m in middle {
        let mut queue = VecDeque::from([m]);
        let mut visited = HashSet::from([m]);
        let mut paths: HashMap<&str, &str> = HashMap::new();
        let mut found = vec![];

        while let Some(curr) = queue.pop_front() {
            let Some(connected) = map.get(curr) else {
                continue;
            };

            if connected.len() == 2 {
                let mut path = vec![curr];
                let mut cur = curr;
                while let Some(&prev) = paths.get(&cur) {
                    path.push(prev);
                    cur = prev;
                }
                path.reverse();
                found.push(path);
            }

            if found.len() == 4 {
                if found[0].len() == found[1].len()
                    && found[1].len() == found[2].len()
                    && found[2].len() == found[3].len()
                {
                    return Ok(found[0][0]);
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
