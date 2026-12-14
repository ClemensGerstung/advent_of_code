pub mod pt1;

fn main() {
    let content = include_str!("barcodes.txt");
    let lines: Vec<&str> = content.lines().collect();

    // let sequences = pt1::solve_all(lines.clone());
    // let count: usize = sequences.iter().map(|s| s.len()).sum();

    let string = lines.iter().fold("".to_string(), |mut acc, c| {
        acc.push_str(*c);
        acc
    });

    let sequences = pt1::solve(string.trim());

    println!("number of instructions: {}", sequences.len());
}
