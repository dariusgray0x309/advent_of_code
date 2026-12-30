use std::collections::HashMap;

fn main() {
    let program = "vvvvvv";

    let mut map: HashMap<char, usize> = HashMap::new();
    map.insert('r', 0);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);

    let mut count: usize = 0;
    let mut steps: usize = 0;

    for letter in program.chars() {
        if map.contains_key(&letter) {
            if let Some(index) = map.get(&letter) {
                //println!("index = {index}");

                let prev = steps;

                loop {
                    steps += 1;

                    if steps % map.len() == *index {
                        break;
                    }
                }

                //println!("steps = {steps}");

                let delta = steps - prev;

                println!("delta = {delta}");

                count += delta;
            }
        }
    }

    println!("answer = {count}");
}