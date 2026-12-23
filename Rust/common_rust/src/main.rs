// make variables.rs as a module.
mod variables;
mod constants;
mod shadows;
mod data_types;
mod array_invalid_access_practice;

// you can bring the function to here too
use variables::variable;
use constants::constant;
use shadows::shadow;
use data_types::numerical_operation;
use data_types::tuple;
use data_types::array;
use array_invalid_access_practice::array_invalid_access;

fn main() {
    // you can call it directly
    variables::variable();
    constants::constant();
    shadows::shadow();
    data_types::numerical_operation();
    data_types::tuple();
    data_types::array();
    array_invalid_access_practice::array_invalid_access();

    println!("\n ============= Below this, I re-call the functions via the `use` that i brought previously. =============");

    // or you can call it by the `use`
    variable();
    constant();
    shadow();
    numerical_operation();
    tuple();
    array();
    array_invalid_access();
}
