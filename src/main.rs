use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!();
    println!("🎯 Welcome to the Guessing Game!");
    println!();
    println!("I'm thinking of a number between 1 and 100...");
    println!("Can you guess it? 🤔");
    println!();

    let secret_number: i32 = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("👉 Enter your guess:");

        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("❌ Failed to read input.");

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("⚠️  Please enter a valid number!\n");
                continue;
            }
        };

        println!("🔹 You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("\n🎉 Congratulations! You guessed the right number! 🎉");
                break;
            }
            Ordering::Less => println!("📉 Too small! Try again.\n"),
            Ordering::Greater => println!("📈 Too big! Try again.\n"),
        }
    }

    println!("--------------------------------");
    println!("🏁 Thanks for playing! See you next time!");
}
