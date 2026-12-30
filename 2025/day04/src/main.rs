use std::fmt::Display;

fn print_2d_vec<T, R>(v: &[R])
where
    T: Display,
    R: AsRef<[T]>,
{
    for line in v {
        for element in line.as_ref() {
            print!("{}", element);
        }
        println!();
    }
}

fn input_to_2d_vec(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn main() {
    let input = include_str!("shortinput.txt");
    println!("{}", input);
    let v = input_to_2d_vec(input);
    println!();
    print_2d_vec(&v);
}
