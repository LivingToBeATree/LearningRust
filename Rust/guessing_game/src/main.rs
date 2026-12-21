// this is a standard library, for input/output 
use std::io;
// another standard library, for comparing values
use std::cmp::Ordering;

// We use our previously rand dependency from toml here. "prelude" contains the most commonly used part of a library/dependency
use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    // `loop` {} so you can play undefinately.
    loop {
        println!("Input your number here:");

        // `let` statement are used to declare a variable.
        // `mut` means mutable, mutable means can be change. Don't use mut if this variable are meant to stay as immutable.
        // `String::new()` are an associated function (more of this later) that creates an empty instance of a string.
        let mut guess = String::new();

        // `rng()` to generate random number and `random_range()` to set the range and pick from the number given at the argument
        let secret_number = rand::rng().random_range(1..=100);

        // another associated function, this time from the io standard library which handle an input.
        io::stdin()
            // calls a method of `read_line` to... well, read lines or specificaly our previous input and append that into a string.
            // we pass `&mut guess` as its argument too here, this tell it what string to store we input in.
            // `&` indicates a "reference". Reference are immutable by default, so we use this to make it mutable.
            .read_line(&mut guess)

            // read_line puts whatever we input enters into the string we pass to it, but it also returns a `Result` (an enum that contains `Ok` and `Err` variants) value.
            // `Result` have `expect() method`. Will explain this further but for now that's about it.
            // The code still compiles, but without this `expect()`, i will get a warning and i don't want that.
            .expect("Failed to read line");
        
        // Rust allows us to "shadow" previous variables, so this declaration will not results in an error.
        // Shadowing allows us to declare a variable using an existing variable's name without making a new one.
        // `trim()` to cut out any whitespace, `parse()` to converts string to another data type, here, we do number via guess: 32. and `match` expression.
        let guess: u32 = match guess.trim().parse() {
            // here we appraoch things a bit differently.
            // `parse` returns a `Result` value, so rather than using `expect` here, we will adress those variants head on.
            Ok(num) => num,
            Err(_) => continue,
        };

        // `cmp()` here compares two values and can be called on anything that can be compared. We take *secret_number* here as a reference and compare it with *guess*.
        // It will return a variant of `Ordering` (enum). Here we use the `match` expression to decide what to do next based on which variant of Ordering was returned.
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You guessed it!");
                // `break` the loop if guessed correctly
                break;
            },
        }
    
        println!("The secret number is {secret_number}!");

        println!("You guessed: {guess}");
    }
}