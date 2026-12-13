pub mod pt1;
pub mod pt2;

fn main() {
    let mut content = include_str!("program.txt");
    content = content.trim();

    let dist = pt2::solve(content.into());
    println!("Distance: {}", dist);
}
