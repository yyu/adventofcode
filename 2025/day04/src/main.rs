use std::fmt::Display;

fn print_grid<T, ROW>(grid: &[ROW])
where
    T: Display,
    ROW: AsRef<[T]>,
{
    for row in grid {
        for element in row.as_ref() {
            print!("{}", element);
        }
        println!();
    }
}

fn input_to_grid(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

const DIRS: [(isize, isize); 8] = [
    (-1, -1), (-1, 0), (-1, 1),
    (0, -1), (0, 1),
    (1, -1), (1, 0), (1, 1),
];

fn neighbors<T, ROW>(grid: &[ROW], row: usize, col: usize) -> impl Iterator<Item = T>
where
    T: Copy,
    ROW: AsRef<[T]>,
{
    DIRS.iter().filter_map(move |&(delta_row, delta_col)| {
        let neighbor_row = row.checked_add_signed(delta_row)?;
        let neighbor_col = col.checked_add_signed(delta_col)?;
        grid.get(neighbor_row)
            .and_then(|r| r.as_ref().get(neighbor_col))
            .copied()
    })
}

fn scan_grid<T, ROW>(grid: &[ROW], roll: T, marker: T) -> u32
where
    T: Copy + Display + PartialEq,
    ROW: AsRef<[T]>,
{
    let mut n = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &val) in row.as_ref().iter().enumerate() {
            // has to be a roll itself
            if val != roll {
                print!("{}", val);
                continue;
            }
            // check the surrounding positions
            if neighbors(grid, r, c).filter(|&e| e == roll).count() < 4 {
                n += 1;
                print!("{}", marker);
            } else {
                print!("{}", val);
            }
        }
        println!();
    }
    n
}

fn main() {
    let input = include_str!("input.txt");
    println!("{}\n", input);

    let grid = input_to_grid(input);
    print_grid(&grid);
    println!();

    let result = scan_grid(&grid, '@', 'x');
    println!("\nResult: {}\n", result);
    assert!(result == 13 || result == 1363);
}
