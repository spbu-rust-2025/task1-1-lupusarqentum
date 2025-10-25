use std::io;

fn main() {
    let mut input = String::new();
    let result = io::stdin().read_line(&mut input);
    match result {
        Ok(_) => {}
        Err(_) => {
            println!("Failed to read stdin!");
            return;
        }
    };
    let mut accumulator: i32 = 0;
    for part in input.split(' ') {
        let number: i32 = match part.trim().parse() {
            Ok(x) => x,
            Err(_) => {
                println!("Not a number was given!");
                return;
            }
        };
        accumulator += number;
    }
    println!("{}", accumulator);
}
