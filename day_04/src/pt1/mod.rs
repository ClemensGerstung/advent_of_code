use std::collections::BTreeSet;

fn matches(barcode: &str, pattern: &String) -> bool {
    for barcode_index in 0..barcode.len() {
        let pattern_index = barcode_index % pattern.len();

        let bc = &barcode[barcode_index..barcode_index + 1];
        let pc = &pattern[pattern_index..pattern_index + 1];

        let cmp =
            bc == "?" && pc == "?" || bc != "?" && pc != "?" && bc == pc || bc == "?" && pc != "?";
        if !cmp {
            return false;
        }
    }

    true
}

fn mrg(strs: Vec<&str>, str_len: usize) -> Result<String, ()> {
    let mut string = String::new();

    for idx in 0..str_len {
        let a: Vec<&str> = strs
            .iter()
            .filter(|str| str.len() > idx)
            .map(|str| &str[idx..idx + 1])
            .filter(|str| *str != "?")
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        if a.len() > 1 {
            return Err(());
        }

        string.insert_str(idx, if a.is_empty() { "?" } else { a[0] });
    }

    Ok(string)
}

fn iterate(barcode: &str) -> Result<String, ()> {
    let len = barcode.len();
    for step in 1..=len {
        let u = len;

        let mut strs = Vec::<&str>::new();
        for index in (0..u).step_by(step) {
            let upper = len.min(index + step);
            strs.push(&barcode[index..upper]);
        }

        if strs.len() == 1 {
            let a = strs[0];
            if matches(barcode, &a.to_string()) {
                return Ok(a.to_string());
            }
        } else {
            match mrg(strs, step) {
                Ok(merged) => {
                    if matches(barcode, &merged) {
                        return Ok(merged);
                    }
                }
                Err(()) => {}
            }
        }
    }

    eprintln!("could nof find a solution for {}", barcode);
    Err(())
}

pub fn solve(barcode: &str) -> Vec<char> {
    let chars: Vec<char> = barcode
        .chars()
        .filter(|c| *c != '?')
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    if chars.len() == 0 {
        return vec!['?'];
    }

    let res = iterate(barcode).unwrap();

    res.chars().collect()
}

pub fn solve_all(barcodes: Vec<&str>) -> Vec<Vec<char>> {
    barcodes.iter().map(|line| solve(line.trim())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(barcode = {
        "rgbrgbrgbr", "?rv", "o??v???y", "??bg?v??", "??b?????", "???", "?o??vv"
    }, sequence = {
        vec!['r','g','b'], vec!['v','r'], vec!['o','?','y','v','?'], vec!['?','v','b','g'], vec!['b'], vec!['?'], vec!['v', 'o', '?', '?', 'v']
    })]
    fn validate(barcode: &str, sequence: Vec<char>) {
        let seq = solve(barcode);
        assert_eq!(seq, sequence, "expected {:?} but got {:?}", sequence, seq);
    }

    #[parameterized(barcode = {
        "o??v???y","??bg?v??", "o??v???y", "?o??vv"
    }, pattern = {
        "ovyvo", "vvbg", "ovy", "vovov"
    }, result = {
        true, true, false, true
    })]
    fn validate_matches(barcode: &str, pattern: &str, result: bool) {
        let res = matches(barcode, &pattern.to_string());
        assert_eq!(res, result);
    }
}
