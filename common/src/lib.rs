use std::fs::File;
use std::io::Read;

pub fn read_file(file_path: &str) -> String {
    let mut sample = File::open(file_path).unwrap();
    let mut data = String::new();

    let _ = sample.read_to_string(&mut data);

    data
}
