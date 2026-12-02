use common::read_file;
use itertools::Itertools;
use std::{collections::HashMap, fmt::Error, println};

fn read_sample() -> Result<HashMap<u64, usize>, Error> {
    let data = read_file(&format!("{}/input.txt", env!("CARGO_MANIFEST_DIR")));

    let indices = data.split("\n");

    let mut counts: HashMap<u64, usize> = HashMap::new();

    for item in indices {
        *counts
            .entry(item.parse::<u64>().expect("Not a valid number"))
            .or_insert(0) += 1;
    }

    Ok(counts)
}

fn main() {
    let parsed_input: Vec<u64> = read_sample()
        .unwrap()
        .iter()
        .sorted_by(|a, b| b.1.cmp(a.1))
        .map(|v| v.0.to_owned())
        .collect();

    println!("{:?}", parsed_input);

    let pro: u64 = parsed_input.iter().take(3).product();

    println!("{:?}", pro);
}
