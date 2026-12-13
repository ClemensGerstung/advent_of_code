pub mod pt1;
pub mod pt2;

fn main() {
    let content = include_str!("forest.txt");
    let length = content.lines().map(|l| l.len()).max().unwrap();
    let c = content.trim().replace("\n", "");

    let trees = pt2::solve(c, length);
    println!("number of squares: {}", trees);
}
