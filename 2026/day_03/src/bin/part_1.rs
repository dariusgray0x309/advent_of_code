use std::fs;

fn main() -> anyhow::Result<()> {
    let current_dir = std::env::current_dir()?;

    let path = format!(
        "{}/src/part_1_examples/puzzle_input/example_1.txt",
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

fn count_squares(grid: &[Vec<char>]) -> usize {
    let max_rows = grid.len();
    let max_cols = grid[0].len();
    //println!("{max_rows} rows, {max_cols} cols");

    let mut num_squares: usize = 0;

    for (row_idx, row) in grid.iter().enumerate() {
        for (col_idx, val) in row.iter().enumerate() {
            if *val != '#' {
                continue;
            }

            let mut distance: usize = 1;

            while row_idx + distance < max_rows && col_idx + distance < max_cols {
                // println!("starting at :({}, {})", row_idx, col_idx);

                let matches_upper_right: bool = grid[row_idx][col_idx + distance] == '#';

                if !matches_upper_right {
                    // println!(
                    //     "Upper right element from ({},{}) was not a '#'... skipping",
                    //     row_idx, col_idx
                    // );
                    distance += 1;
                    continue;
                }

                let matches_bottom_left: bool = grid[row_idx + distance][col_idx] == '#';

                if !matches_bottom_left {
                    // println!(
                    //     "Lower left element from ({},{}) was not a '#'... skipping",
                    //     row_idx, col_idx
                    // );
                    distance += 1;
                    continue;
                }

                let matches_bottom_right: bool =
                    grid[row_idx + distance][col_idx + distance] == '#';

                if !matches_bottom_right {
                    // println!(
                    //     "Lower right element from ({},{}) was not a '#'... skipping",
                    //     row_idx, col_idx
                    // );
                    distance += 1;
                    continue;
                }

                println!("found a square!");
                num_squares += 1;
                distance += 1;
            }
        }
    }

    num_squares
}
