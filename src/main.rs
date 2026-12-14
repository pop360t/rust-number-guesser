use rand::RngExt;
use std::{cmp::Ordering, io::{self, Write}};

fn main() {
    println!("Guess the number between 1 and 100\n");

    let secret_number = rand::rng().random_range(1..=100);
    let mut attempts = 0;

    // Game loops ends when user guesses correctly
    loop {
        print!("Guess a number: ");
        io::stdout().flush().unwrap();

        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number");
                continue;
            }
        };

        attempts += 1;

        // Checks if the guess is less than, greater than, or equal to the secret number
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too low!"),
            Ordering::Greater => println!("Too high!"),
            Ordering::Equal => {println!("You won! It took {attempts} attempts"); break}
        }
    }
}
