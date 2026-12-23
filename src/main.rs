use std::{f64, io};

enum TempUnit {
    Celsius(f64),
    Fahrenheit(f64),
}
impl TempUnit {
    fn universal_convert(&self) -> TempUnit {
        match self {
            TempUnit::Celsius(c) => TempUnit::Fahrenheit(c * 9.0 / 5.0 + 32.0),
            TempUnit::Fahrenheit(f) => TempUnit::Celsius(((f - 32.0) * 5.0 / 9.0)),
        }
    }
}

const VERSION: &str = "2.0.0";

fn main() {
    println!("Welcome to the temp converter! ^-^ \n───────────────╮");
    println!("Version = {} │", VERSION);
    println!("───────────────╯\n Currently supported: \n 1. Celsius \n 2. Fahrenheit");
    loop {
    let chosen_unit: i64 = loop {
    
        let mut unit_input = String::new();
        io::stdin()
            .read_line(&mut unit_input)
            .expect("Error occured while taking input");

        let input: i64 = match unit_input.trim().parse::<i64>() {
            Ok(input_valid) => input_valid,
            Err(_) => continue,
        };
        match input {
            1 | 2 => break input,
            _ => continue,
        };
    };
    let value: f64 = loop {
        println!("Input a value to be converted");
        let mut value = String::new();
        io::stdin()
            .read_line(&mut value)
            .expect("Error occured while taking value");
        let value: f64 = match value.trim().parse::<f64>() {
            Ok(int_value) => break int_value,
            Err(_) => continue,
        };
     };
    let temp = match chosen_unit {
        1 => TempUnit::Celsius((value)),
        2 => TempUnit::Fahrenheit((value)),
        _ => unreachable!()
    };
    let converted = temp.universal_convert();
    match converted {
        TempUnit::Celsius(c) => println!("Converted value: {}°C", c),
        TempUnit::Fahrenheit(f) => println!("Converted value: {}°F", f)
    }
    }
    
}

