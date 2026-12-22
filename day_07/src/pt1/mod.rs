use std::collections::HashMap;

use crate::pt1::Steps::Absolute;

#[derive(Debug)]
enum Steps {
    Absolute(i32, i32),
    Relative(String, i32, i32),
    Between(String, String),
}

fn iterate(current: &Steps, map: &HashMap<&str, Steps>) -> (i32, i32) {
    match current {
        Absolute(x, y) => (*x, *y),
        Steps::Relative(id, dx, dy) => {
            let n = &map[id.as_str()];
            let other = iterate(n, map);
            (other.0 + dx, other.1 + dy)
        }
        Steps::Between(a, b) => {
            let other_a = iterate(&map[a.as_str()], map);
            let other_b = iterate(&map[b.as_str()], map);

            let dx = i32::abs(other_a.0 - other_b.0) / 2;
            let dy = i32::abs(other_a.1 - other_b.1) / 2;

            let minx = i32::min(other_a.0, other_b.0);
            let miny = i32::min(other_a.1, other_b.1);

            (minx + dx, miny + dy)
        }
    }
}

pub fn solve(instructions: Vec<&str>) -> Result<(i32, i32), ()> {
    let mut map = HashMap::new();
    for instruction in instructions {
        let parts: Vec<&str> = instruction.split(" ").collect();
        let id = parts[0];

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

        map.insert(id, step);
    }

    let shovel = &map["SHOVEL"];
    let pos = iterate(&shovel, &map);

    Ok(pos)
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
