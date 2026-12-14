use std::collections::{HashSet, VecDeque};

use crate::common::{Actions, apply};

#[derive(Debug, PartialEq, Eq, Hash)]
struct Token {
    action: Actions,
    prev: usize,
}

fn iterate(available: &Vec<Actions>) -> HashSet<usize> {
    let mut results = HashSet::<usize>::new();
    let mut queue = VecDeque::<Token>::new();

    available.iter().for_each(|a| {
        queue.push_back(Token {
            action: *a,
            prev: 0,
        });
    });

    while let Some(token) = queue.pop_front() {
        let res = apply(&token.action, token.prev);

        if res >= 10000 || res == 0 || !results.insert(res) {
            continue;
        }

        for next in available {
            let nt = Token {
                action: next.clone(),
                prev: res,
            };

            queue.push_back(nt);
        }
    }

    results
}

pub fn solve(buttons: &str) -> usize {
    let actions = crate::common::parse(buttons);

    let results = iterate(&actions);

    results.iter().sum()
}
