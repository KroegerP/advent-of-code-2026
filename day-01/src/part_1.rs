use std::{collections::HashMap, fmt::Error, fs::File, io::Read, println};

pub fn read_sample() -> Result<HashMap<u64, usize>, Error> {
    let mut sample = File::open("./src/input.txt").unwrap();
    let mut data = String::new();

    let _ = sample.read_to_string(&mut data);

    let indices = data.split("\n");
    
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for item in indices {
        *counts.entry(item.parse::<u64>().expect("Not a valid number")).or_insert(0) += 1;
    }

    Ok(counts)
}

fn get_top_n_frequencies(freq_map: HashMap<u64, usize>, n: u8) -> Vec<u64> {
    let mut top_indices: Vec<u64> = vec![];

    let mut changable_map = freq_map.clone();

    for _ in 0..n {
        if let Some(max_val) = changable_map.clone().iter().max_by(|a, b| a.1.cmp(b.1) )  {
            top_indices.push(*max_val.0);
            
            changable_map.remove(max_val.0);
        }
    }

    top_indices
}

pub fn solve_part_1() {
    let res = read_sample().unwrap();
    let result: Vec<u64> = get_top_n_frequencies(res, 3);

    println!("{:?}", result);

    let pro: u64 = result.iter().product();

    println!("Part 1: {:?}", pro);

}
