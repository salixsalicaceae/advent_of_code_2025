use day_02::part1::process;

fn main() {
    let file = include_str!("../../input.txt");
    let result = process(file);
    println!("Part 1: {result}");
}