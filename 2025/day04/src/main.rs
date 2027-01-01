fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = include_str!("input.txt");
    println!("{}\n", input);

    let mut grid: day04::grid::Grid = input.parse()?;
    println!("{}", grid);

    let result = grid.scan();

    println!("\nResult: {}\n", result);
    assert!(result == 13 || result == 1363);

    let result = grid.modify();
    println!("Modified Grid:");
    println!("{}", grid);
    println!("\nResult: {}\n", result);

    Ok(())
}
