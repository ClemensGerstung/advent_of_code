// Step 0: (r)rybryb => (, rybryb, 0) ->  6
// Step 1: (r)rybryb => (r, ybryb, 6) -> 12
// Step 2: (r)ybryb  => (rr, ybyb, 4) -> 16
// Step 3: (b)ybyb   => (rrb, yyb, 6) -> 22
// Step 4: (b)yyb    => (rrbb, yy, 4) -> 26
// Step 5: (y)yy     => (rrbby, y, 6) -> 32
// Step 6: (y)y      => (rrbbyy, , 0) -> 32

pub fn solve(data: String) -> i32 {
    let base = vec!["r", "o", "y", "g", "b", "v"];

    let mut input = "r".to_string();
    let mut process = data;
    let mut total = 0;

    while !process.is_empty() {
        let len = input.len();
        let char = &input[len - 1..];

        let curr = match base.iter().position(|b| *b == char) {
            Some(index) => index as i32,
            None => return 0,
        };

        let (dist, color) = base
            .iter()
            .enumerate()
            .map(|(i, b)| {
                if process.contains(*b) {
                    let diff = (i as i32) - curr;
                    (if diff <= 0 { 6 + diff } else { diff }, b)
                } else {
                    (0, b)
                }
            })
            .max_by(|(x, _), (y, _)| x.cmp(y))
            .unwrap();

        input = input.to_string() + color;
        process = process
            .splitn(2, color)
            .fold("".to_string(), |v, c| v.to_string() + c);

        total += dist;
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(program = {
            "rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"
        }, distance = {
            32, 33, 55, 103
        })]
    fn validate(program: &str, distance: i32) {
        let data = program.to_string();
        let traveled = solve(data);
        assert_eq!(traveled, distance);
    }
}
