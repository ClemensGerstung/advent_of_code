fn is_tree(data: &String, x: usize, y: usize, length: usize) -> bool {
    let pos = y * length + x;

    &data[pos..pos + 1] == "#"
}

//   0 1 2 3 4
// 0 a c   a c
// 1 b d   b d
// 2
// 3 a c   a c
// 4 b d   b d
pub fn solve(data: String, length: usize) -> i32 {
    let mut count = 0;

    for i in 1..length {
        let diff = length - i;

        for x in 0..diff {
            for y in 0..diff {
                let pos = vec![(x, y), (x, y + i), (x + i, y + i), (x + i, y)];

                let tree = pos.iter().all(|(x0, y0)| is_tree(&data, *x0, *y0, length));
                if tree {
                    count += 1;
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
            ".#..#...........#..#.....",
            "...........##...##.......",
            "#.###.##.###.##.#.#..##.#",
            "#..#.##..##.#..#",
            "#...#.......#.#.....#.#.#",
            "#...#...........#...#.......#...#...........#...#",
            ".##...##.#.....#.##...##.",
            "#.#.#.....#.#.#.....#.#.#",
            "#########################"
        }, stride = {
            5, 5, 5, 5, 4, 5, 7, 5, 5, 5
        }, expected_trees = {
            1, 1, 1, 1, 2, 2, 2, 2, 5, 30
        })]
    fn validate(program: &str, stride: usize, expected_trees: i32) {
        let data = program.to_string();
        let counted_trees = solve(data, stride);
        assert_eq!(
            counted_trees, expected_trees,
            "expected {} trees but counted {}",
            expected_trees, counted_trees
        );
    }
}
