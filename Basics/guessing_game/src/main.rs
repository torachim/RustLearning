use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main() {
    println!("Welcome to Guess a Number!");

    let random_number: u32 = rand::thread_rng().gen_range(1..=100);

    println!("Guess a Number between 1 and 100");

    loop {
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Wrong Input! Please Enter an Integer between 1 and 100!");
                continue;
            },
        };

        println!("You guessed: {guess}");

        match guess.cmp(&random_number) {
            Ordering::Less => println!("Too Small, try agein!"),
            Ordering::Greater => println!("Too Big, try again!"),
            Ordering::Equal => {
                println!("You Win!");
                break;
            }
        }
    }
}
