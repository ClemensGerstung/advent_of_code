use std::collections::HashMap;

pub fn solve(data: Vec<i32>) -> ([i32; 3], i32) {
    let mut summed = HashMap::<i32, i32>::new();

    for i in data {
        let count = summed.entry(i).or_insert(0);

        *count += 1;
    }

    let a = summed.iter().max_by(|(_, x), (_, y)| x.cmp(y)).unwrap();
    let b = summed
        .iter()
        .filter(|(k, _)| *k != a.0)
        .max_by(|(_, x), (_, y)| x.cmp(y))
        .unwrap();
    let c = summed
        .iter()
        .filter(|(k, _)| *k != a.0 && *k != b.0)
        .max_by(|(_, x), (_, y)| x.cmp(y))
        .unwrap();

    ([*c.0, *b.0, *a.0], *a.0 * *b.0 * *c.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let data = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let (ids, checksum) = solve(data);
        assert_eq!(ids, [76, 43, 57]);
        assert_eq!(checksum, 186276);
    }
}
