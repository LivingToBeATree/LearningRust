// If you didn't explicitly say `pub`, it will be private.
pub fn variable() {
    // this variable below are immutable and unused.
    // let x = 5;
    let mut x = 5;

    println!("\n here are variables practice:");

    println!("I declare upon ye. {x}!");

    // we will learn mutation here.
    // If that x is not a mutable variable, then this will not work because we're trying
    // to overwrite an immutable variable.
    x = 6;
    println!("I re-declare upon ye, {x}!");
}