use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> anyhow::Result<()> {
    // key = ID, value = count
    let mut map: HashMap<u64, u64> = HashMap::new();

    let current_dir = std::env::current_dir()?;

    let path = format!("{}/src/puzzle_input.txt", current_dir.display());

    let input = File::open(path)?;

    let mut file_reader = BufReader::new(input);

    let mut buffer: String = String::new();

    while file_reader.read_line(&mut buffer)? != 0 {
        let key = buffer.trim().parse::<u64>()?;
        *map.entry(key).or_insert(0) += 1;
        //println!("ID = {}, count = {}", key, map.get(&key).unwrap_or(&0));
        buffer.clear();
    }

    let mut vector: Vec<(u64, u64)> = map.into_iter().collect();

    vector.sort_by(|a, b| b.1.cmp(&a.1));

    {
        let most_common: &[(u64, u64)] = &vector[..3];

        let answer: u64 = product_reduction(most_common);

        println!("part_1 answer = {answer}\n");
    }

    {
        let starting_point = vector.len() - 3;
        let least_common: &[(u64, u64)] = &vector[starting_point..];

        let answer: u64 = product_reduction(least_common);

        println!("part_2 answer = {answer}");
    }

    Ok(())
}

fn product_reduction(input: &[(u64, u64)]) -> u64 {
    let mut answer: u64 = 1;

    for (id, count) in input {
        println!("id = {id}, count = {count}");
        answer *= id;
    }

    answer
}
