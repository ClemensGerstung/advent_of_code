pub fn solve(buttons: &str) -> usize {
    let actions = crate::common::parse(buttons);

    let mut results = vec![0];

    for i in &actions {
        for j in &actions {
            for k in &actions {
                let mut n = crate::common::apply(i, 0);
                n = crate::common::apply(j, n);
                n = crate::common::apply(k, n);

                if !results.contains(&n) {
                    results.push(n);
                    println!(">>> found new combination {:?} {:?} {:?} => {}", i, j, k, n);
                }
            }
        }
    }

    results.iter().sum()
}
