use std::fs;

fn main() -> anyhow::Result<()> {
    let current_dir = std::env::current_dir()?;

    let path = format!(
        "{}/src/part_2_examples/one_square_examples/example_1.txt",
        current_dir.display()
    );

    let content = fs::read_to_string(path)?;

    let grid: Vec<Vec<char>> = obtain_grid(&content);

    print_grid(&grid);

    let num_squares = count_squares(&grid);

    if num_squares == 1 {
        println!("The file has 1 square");
    } else {
        println!("The file has {num_squares} squares");
    }

    Ok(())
}

fn obtain_grid(content: &str) -> Vec<Vec<char>> {
    let grid: Vec<Vec<char>> = content
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    grid
}

fn print_grid(grid: &[Vec<char>]) {
    for row in grid.iter() {
        for &col in row.iter() {
            print!("{}", col);
        }
        println!();
    }
}

fn store_coordinates(grid: &[Vec<char>]) -> Vec<(isize, isize)> {
    let mut output: Vec<(isize, isize)> = Vec::new();

    for (row_idx, row) in grid.iter().enumerate() {
        for (col_idx, val) in row.iter().enumerate() {
            if *val != '#' {
                continue;
            }

            output.push((row_idx as isize, col_idx as isize));
        }
    }

    output
}

fn subtract_2d_vectors(first: &(isize, isize), second: &(isize, isize)) -> (isize, isize) {
    (second.0 - first.0, second.1 - first.1)
}

fn add_2d_vectors(first: &(isize, isize), second: &(isize, isize)) -> (isize, isize) {
    (second.0 + first.0, second.1 + first.1)
}

fn count_squares(grid: &[Vec<char>]) -> usize {
    let max_rows = grid.len();
    let max_cols = grid[0].len();
    //println!("{max_rows} rows, {max_cols} cols");

    let coordinates = store_coordinates(&grid);

    let mut num_squares: usize = 0;

    for first in coordinates.iter() {
        for second in coordinates.iter() {
            println!("\nfirst = ({}, {})", first.0, first.1);

            println!("second = ({}, {})", second.0, second.1);

            let delta = subtract_2d_vectors(first, second);

            println!("delta = ({}, {})", delta.0, delta.1);

            if delta.0 < 0 || delta.1 <= 0 {
                continue;
            }

            // a 90 deg z-axis rotation would take (x,y) and output (-y, x),
            // but since the columns are "x" and the rows are "y",
            // the output is just (delta.0, -delta.1) instead of (-delta.1, delta.0)
            let rotated_by_90 = (-delta.1, delta.0);

            println!("rotated_by_90 = ({}, {})", rotated_by_90.0, rotated_by_90.1);

            let third = add_2d_vectors(second, &rotated_by_90);

            println!("third = ({}, {})", third.0, third.1);

            let fourth = add_2d_vectors(first, &rotated_by_90);

            println!("fourth = ({}, {})", fourth.0, fourth.1);

            if third.0 < 0 || third.1 < 0 {
                continue;
            }

            if fourth.0 < 0 || fourth.1 < 0 {
                continue;
            }

            if (third.0 as usize) >= max_rows || (fourth.0 as usize) >= max_rows {
                continue;
            }

            if (fourth.1 as usize) >= max_cols || (fourth.1 as usize) >= max_cols {
                continue;
            }

            let matches_third_coord = grid[third.0 as usize][third.1 as usize] == '#';

            let matches_fourth_coord = grid[fourth.0 as usize][fourth.1 as usize] == '#';

            if matches_third_coord && matches_fourth_coord {
                println!("found a square!");
                num_squares += 1;
            }
        }
    }

    num_squares
}
