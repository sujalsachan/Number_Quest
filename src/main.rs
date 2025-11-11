use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Welcome to Guessing Game !!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Enter your Guess ( A Number ).");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to Take Input ");

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("Your Guess is {}!", guess);

        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("You Win!");
                break;
            }
            Ordering::Greater => println!("Guess is Bigger!"),
            Ordering::Less => println!("Guess is Smaller!"),
        }

        println!();
    }
}
