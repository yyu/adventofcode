fn largest_2_digit(line: &str) -> u32 {
    let mut a = 0u32;
    let mut b = 0u32;

    for c in line.chars() {
        let i: u32 = c.to_digit(10).unwrap();
        if b > a {
            a = b;
            b = i;
        } else {
            b = b.max(i);
        }
    }

    let largest = a * 10 + b;

    // println!("{line} => {largest}");

    largest
}

fn main() {
    let input = include_str!("input.txt");
    // println!("input:\n{}", input);

    let result: u32 = input.lines()
        .map(largest_2_digit)
        .sum();
    println!("Result: {}", result);
}
