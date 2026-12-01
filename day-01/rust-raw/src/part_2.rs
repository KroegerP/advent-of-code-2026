use std::{collections::HashMap, println};
use crate::part_1::read_sample;

fn get_bottom_n_frequencies(freq_map: HashMap<u64, usize>, n: u8) -> Vec<u64> {
    let mut top_indices: Vec<u64> = vec![];

    let mut changable_map = freq_map.clone();

    for _ in 0..n {
        if let Some(max_val) = changable_map.clone().iter().min_by(|a, b| a.1.cmp(b.1) )  {
            top_indices.push(*max_val.0);
            
            changable_map.remove(max_val.0);
        }
    }

    top_indices
}

pub fn solve_part_2() {
    let res = read_sample().unwrap();

    let result: Vec<u64> = get_bottom_n_frequencies(res, 3);

    println!("{:?}", result);

    let pro: u64 = result.iter().product();

    println!("Part 2: {:?}", pro);

}
