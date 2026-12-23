pub fn constant() {
    // unlike variable, `constant` are always immutable, so we can't use `mut` here
    // some simple math. We tell the constant "THREE_HOURS_IN_SECONDS" that it is an unsigned number through `u32`.
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

    println!("\n here are constant practice:");

    println!("{THREE_HOURS_IN_SECONDS}");
}