pub mod pt1;
pub mod pt2;

fn main() {
    let content = include_str!("lights.txt");

    let trees = pt2::solve(content.lines().collect());
    println!("{:?}", trees);
}
