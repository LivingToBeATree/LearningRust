fn main() {
    println!("Hello, world!");
}

/*
    After running `cargo new <name>` cargo will create new project with some things inside:
        - a src directory
        - a main.rs inside of the src directory
        - a cargo.toml file which is Cargo’s configuration format
        - and a .gitignore that have /target inside of 'em so it won't get tracked by git

    Yes, it will aslo initialize git.
    Tho I removed it from hello_cargo because I initialized git already from root.

    Run `cargo build` to first build it, This will also pin dependencies (if you use any) versions via creating a Cargo.lock file. Then
    Run `cargo run` to complie and run it.

    Cargo also has `cargo check` to quickly complies code BUT does not make an executable and run it.
*/