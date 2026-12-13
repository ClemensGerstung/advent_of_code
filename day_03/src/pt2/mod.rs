#[derive(PartialEq, Eq, Debug)]
struct Vec2D {
    x: usize,
    y: usize,
}

impl Vec2D {
    fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

fn is_tree(data: &String, x: usize, y: usize, length: usize) -> bool {
    let pos = y * length + x;

    &data[pos..pos + 1] == "#"
}

pub fn solve(data: String, length: usize) -> i32 {
    let mut count = 0;

    for i in 1..length {
        let offset = length - i;

        for x in 0..offset {
            for y in 0..offset {
                for rot in 0..i {
                    let pos = vec![
                        Vec2D::new(x + rot, y),
                        Vec2D::new(x, y + i - rot),
                        Vec2D::new(x + i - rot, y + i),
                        Vec2D::new(x + i, y + rot),
                    ];

                    let tree = pos.iter().all(|vec| is_tree(&data, vec.x, vec.y, length));
                    if tree {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(program = {
            "#...#...............#...#",
            ".#.......#.....#.......#.",
            "..#.......#...#.......#..",
            "....#.........#...................#.........#....",
            "#..#..#..............#..#..#..............#..#..#",
            "..#........#...#....#...#...#....#...#........#..",
            "#.###.##.###.##.#.#..##.#",
            "#################################################"
        }, stride = {
            5, 5, 5, 7, 7, 7, 5, 7
        }, distance = {
            1, 1, 1, 1, 6, 6, 5, 196
        })]
    fn validate(program: &str, stride: usize, distance: i32) {
        let data = program.to_string();
        let traveled = solve(data, stride);
        assert_eq!(traveled, distance);
    }
}
