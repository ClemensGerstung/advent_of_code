use crate::common::Actions::{Backspace, Divide, Literal, Multiply, Oct, Replace};

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Actions {
    Literal(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Backspace(),
    Oct(),
}

pub fn apply(action: &Actions, mut n: usize) -> usize {
    match action {
        Literal(l) => {
            if n == 0 {
                *l
            } else {
                n * 10 + l
            }
        }
        Multiply(l) => l * n,
        Divide(l) => n / l,
        Replace(s, r) => {
            let mut nn = 0;
            let mut iter = 0;

            if n == 0 && *s == 0 {
                return *r;
            }

            while n != 0 {
                nn += if n % 10 == *s { *r } else { n % 10_usize } * 10_usize.pow(iter);

                n = n / 10;
                iter += 1;
            }

            nn
        }
        Backspace() => n / 10,
        Oct() => {
            let mut oct = 0;
            let mut iter = 0;
            while n != 0 {
                let r = n % 8;
                oct = oct + r * 10_usize.pow(iter);

                n = n / 8;
                iter += 1;
            }

            oct
        }
    }
}

pub fn parse(buttons: &str) -> Vec<Actions> {
    let mut actions = Vec::<Actions>::new();

    for split in buttons.split(' ') {
        let cmd = split.trim_matches(&['[', ']']);

        if cmd == "bksp" {
            actions.push(Backspace());
        } else if cmd == "oct" {
            actions.push(Oct());
        } else if cmd.starts_with("*") {
            let a = cmd[1..].parse::<usize>().unwrap();
            actions.push(Multiply(a));
        } else if cmd.starts_with("/") {
            let a = cmd[1..].parse::<usize>().unwrap();
            actions.push(Divide(a));
        } else if cmd.contains("->") {
            let a = cmd[0..1].parse::<usize>().unwrap();
            let b = cmd[3..].parse::<usize>().unwrap();
            actions.push(Replace(a, b));
        } else {
            let a = cmd[0..1].parse::<usize>().unwrap();
            actions.push(Literal(a));
        }
    }

    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(action = {
        Literal(5),
        Multiply(3),
        Divide(7),
        Replace(1, 5),
        Backspace(),
        Oct(),
        Oct(),
        Replace(1, 5),
        Backspace(),
        Divide(7),
        Literal(5),
        Replace(1, 5),
        Oct(),
        Backspace(),
        Replace(0, 5),
        Replace(0, 5),
    }, input = {
        0, 0, 0, 0, 0, 0, 156, 125, 24, 13, 5, 101, 625, 5, 0, 102
    }, expected = {
        5, 0, 0, 0, 0, 0, 234, 525, 2, 1, 55, 505, 1161, 0, 5, 152
    })]
    fn validate_apply(action: Actions, input: usize, expected: usize) {
        let res = apply(&action, input);
        assert_eq!(res, expected);
    }
}
