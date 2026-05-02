use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::{self, BufReader, BufWriter};

const FILE : &str = "research.json";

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
    loop{
        println!();
        println!("Ready for Today's Update");
        println!();
        println!("What would you like to do?");

        println!("1. Add Today's Data");
        println!("2. Update Previous Data");
        println!("3. Read Yesterday's Data");
        println!("4. Quit");
        let s = get_input();
    }
}

fn load_file() -> Vec<Days> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(FILE)
        .expect("Error Occured while opening file");
    let reader = BufReader::new(file);

    let res: Vec<Days> = serde_json::from_reader(reader).unwrap_or_else(|_| Vec::new());
    res
}

fn get_input() -> String{
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err(){
        return String::new();
    }
    input.trim().to_string()
}
