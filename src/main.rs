use chrono::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::{self, BufReader, BufWriter};

#[derive(Debug, Serialize, Deserialize)]
pub struct Days {
    day: i32,
    date: DateTime<Utc>,
    height: f64,
    weight: f64,
    food: String,
    final_thoughts: String,
}

fn main() {
    let mut days: Vec<Days> = load_file();
    let utc: DateTime<Utc> = Utc::now();
    
}

fn load_file() -> Vec<Days> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open("research.json")
        .expect("Error Occured while opening file");
    let mut reader = BufReader::new(file);

    let res: Vec<Days> = serde_json::from_reader(reader).unwrap_or_else(|_| Vec::new());
    res
}
