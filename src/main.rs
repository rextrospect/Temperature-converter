use std::{io, num};
use rand::{self, RngExt};

fn main() {
    loop {
        let mut input1:String = String::new();
        let mut input2:String = String::new();
        let mut inputRand:String = String::new();

        println!("Welcome to this CLI temperature converter. ^C to quit ^-^");
        println!("---------------------------------------------------------");
        print!("1. Convert from Celsius\n2. Convert from Fahrenheit\n3. Convert pseudorandomly generated number\n ");
        io::stdin().read_line(&mut input1).unwrap();
        let input1:i32 = match input1.trim().parse::<i32>() {
            Ok(num) => num,
            Err(_) => continue,
        };
        
    }
}
