use itertools::Itertools;
use std::{collections::HashMap, fmt::Error, fs::File, io::Read, println};

fn read_sample() -> Result<HashMap<u64, usize>, Error> {
    let mut sample = File::open("../sample.txt").unwrap();
    let mut data = String::new();

    let _ = sample.read_to_string(&mut data);

    let indices = data.split("\n");
    
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for item in indices {
        *counts.entry(item.parse::<u64>().expect("Not a valid number")).or_insert(0) += 1;
    }

    Ok(counts)
}

fn main() {
    let parsed_input: Vec<u64> = read_sample().unwrap().iter().sorted_by(|a, b| b.1.cmp(a.1)).map(|v| v.0.to_owned()).collect();

    println!("{:?}", parsed_input);

    let pro: u64 = parsed_input.iter().take(3).product();

    println!("{:?}", pro);
}
