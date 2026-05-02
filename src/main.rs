use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::{self, BufReader, BufWriter};
use std::process::exit;

const FILE: &str = "research.json";

#[derive(Debug, Serialize, Deserialize)]
pub struct Days {
    day: i32,
    date: DateTime<Utc>,
    height: f64,
    weight: f64,
    bmi: f64,
    breakfast: String,
    lunch: String,
    dinner: String,
    snacks: String,
    workout_duration: String,
}

fn main() {
    let mut days: Vec<Days> = load_file();
    loop {
        println!();
        println!("Ready for Today's Update");
        println!();
        println!("What would you like to do?");

        println!("1. Add Today's Data");
        println!("2. Update Last Data Entry");
        println!("3. Read Last 7 Days Data");
        println!("4. Quit");
        let s = get_input("Enter which Operation to take 1,2,3..");

        match s.as_str() {
            "1" => add_record(&mut days),
            "2" => update_record(&mut days),
            "3" => read_data(&days),
            "4" => {
                println!("Congrats, on coming one step closer to a healty life");
                save_file(&days);
                exit(0);
            },
            _ => println!("Error input please try again"),
        }
    }
}

fn add_record(days: &mut Vec<Days>) {
    let day = days.len() as i32 + 1;
    let date: DateTime<Utc> = Utc::now();
    let height: f64 = get_input("Enter you height in cm").parse().unwrap();
    let weight: f64 = get_input("Enter you weight in kg").parse().unwrap();
    let bmi = weight / (height / 100.0).powf(2.0);
    let breakfast = get_input("What did you have for breakfast?");
    let lunch = get_input("What did you have for lunch?");
    let dinner = get_input("What did you have for dinner?");
    let snack = get_input("What did you have for snacks?");

    let workout = get_input("How many hours did you workout today?");

    let cur_day = Days {
        day: day,
        date: date,
        height: height,
        weight: weight,
        bmi: bmi,
        breakfast: breakfast,
        lunch: lunch,
        dinner: dinner,
        snacks: snack,
        workout_duration: workout,
    };
    days.push(cur_day);
}

fn update_record(days : &mut Vec<Days>){
    days.pop();
    add_record(days);

}

fn read_data(days : &Vec<Days>){
    let mut first = days.len();

    if first >= 7{
        first = first-7;
    } else {
        first = 0;
    }

    for i in first..days.len(){
        println!();
        println!("----------------------------------------------------------");
        println!("Day : {}", days[i].day);
        println!();
        println!("Height : {}", days[i].height);
        println!();
        println!("Weight : {}", days[i].weight);
        println!();
        println!("BMI : {:02}", days[i].bmi);
        println!();
        println!("BREAKFAST");
        println!("{}", days[i].breakfast); 
        println!();
        println!("LUNCH");
        println!("{}", days[i].lunch);
        println!();
        println!("DINNER");
        println!("{}", days[i].dinner);
        println!();
        println!("SNACKS");
        println!("{}", days[i].snacks);
        println!();
        println!("Workout");
        println!("{}", days[i].workout_duration);
        println!("----------------------------------------------------------");
        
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

fn save_file(content : &Vec<Days>){
    let file = OpenOptions::new().write(true).create(true).open(FILE).expect("Error");
    let writer = BufWriter::new(file);
    serde_json::to_writer(writer, content).unwrap();
}

fn get_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return String::new();
    }
    input.trim().to_string()
}
