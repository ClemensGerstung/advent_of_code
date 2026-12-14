pub mod common;
pub mod pt1;
pub mod pt2;

fn main() {
    let buttons = "[*7] [*9] [bksp] [0->9] [/3] [1->9] [oct] [3] [5]";

    let sum = pt2::solve(buttons);
    println!("{}", sum);
}
