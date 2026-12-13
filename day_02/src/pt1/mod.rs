pub fn solve(data: String) -> i32 {
    let base = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut last = 0;
    let mut traveled = 0;

    for c in data.chars() {
        let curr = match base.iter().position(|b| *b == c) {
            Some(index) => index as i32,
            None => continue,
        };

        let diff = curr - last;
        let dist = if diff <= 0 { 6 + diff } else { diff };

        last = curr;
        traveled += dist
    }

    traveled
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(program = {
            "obbvb", "roygbv", "vbgyor", "vvvvvv"
        }, distance = {
            16, 11, 30, 35
        })]
    fn validate(program: &str, distance: i32) {
        let data = program.to_string();
        let traveled = solve(data);
        assert_eq!(traveled, distance);
    }
}
