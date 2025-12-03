use {{crate_name}}::part2::process;

fn main() {
    let file = include_str!("../../input.txt");
    let result = process(file);
    println!("Part 2: {result}");
}