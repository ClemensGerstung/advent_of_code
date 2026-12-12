pub mod pt1;
pub mod pt2;

pub fn main() {
    let content = include_str!("values.txt");
    let data = content
        .split("\n")
        .map(|v| v.parse::<i32>().unwrap_or(0))
        .collect();
    let (ids, checksum) = pt2::solve(data);

    println!(
        "ids: {}, {}, {}\nchecksum: {}",
        ids[0], ids[1], ids[2], checksum
    );
}
