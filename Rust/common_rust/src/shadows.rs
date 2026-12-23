pub fn shadow() {
    // here we learn what is happening behing shadowing.

    // say we first have a variables x
    let x = 5;

    // then we re-defined what x is and shadow it.
    // We take the original x value and adds + 1 to tis value, resulting x = 6.
    // from now, Rust will know that x = 6.
    let x = x + 1;

    println!("\n here are constant practice:");

    println!("I shadow upon ye, {x}!");

    {
        // say, we open an inner scope within the function.
        // and we do sum shadowing again.

        // this time, we don't take the original x value, but the shadowing x
        // being the number 6.
        let x = x * 2;

        println!("I shadow upon ye, {x}! (this is from inner scope, btw.)");

        // because we shadow this at here, the current shadowing x (6) is not shadowed by the inner scope shadows.
    }
}