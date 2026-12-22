pub mod pt1;
pub mod pt2;

fn main() {
    let content = include_str!("instructions.txt");

    let pos = pt2::solve(content.lines().collect());
    println!("X is at {:?}", pos);
}
