# Rust Learning Update thingy

### 📅 21/12/2026 - printing, mutable & immutable, associated functions, referencing, shadowing
* **Goal:** Understand fundamental of Rust.
* **What I built:** manual practice with at [helloWorld](./Rust/helloWorld), cargo practice at [hello_cargo](./Rust/hello_cargo), and a simple guessing game at [guessing_game](./Rust/guessing_game).
* **Takeaway:** just use cargo, no need to go manual, and shadowing is cool asf.

<details>
<summary><b>💡 Code Snippet</b></summary>

```rust
let mut guess = String::new();

// Like this is low-key quite neat
let guess: u32 = match guess.trim().parse() {
    Ok(num) => num,
    Err(_) => continue,
};
```
</details>

---

### 📅 22/12/2026 - further on variables, constant, shadowing, and a bit of data type
* **Goal:** Understand how the common things of programming are handled at Rust.
* **What I built:** variable mutation at [variables](./Rust/common_rust/src/variables.rs), a bit of constant practice at [constants](./Rust/common_rust/src/constants.rs), more of shadowing at [shadows](./Rust/common_rust/src/shadows.rs), and a bit of practice at data type revolving integers, floats, and numerical operations at [data_types](./Rust/common_rust/src/data_types.rs).
* **Takeaway:** Rust are really, and by that i mean REALLY strict, and I kinda like it... And fell asleep again.

<details>
<summary><b>💡 Code Snippet</b></summary>

```rust
// I don't know what to put here, man.
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

println!("\n here are constant practice:");

println!("{THREE_HOURS_IN_SECONDS}");
```
</details>

---

### 📅 23/12/2026 - further on data types and array practice
* **Goal:** Continuing yesterday's progress because I accidentaly fell asleep.
* **What I built:** booleans, char, tuples, and array practice at [data_types](./Rust/common_rust/src/data_types.rs), and an array invalid access at [array_invalid_access](./Rust/common_rust/src/array_invalid_access_practice.rs).
* **Takeaway:** Buy a coffee so I can continue working without falling asleep.

<details>
<summary><b>💡 Code Snippet</b></summary>

```rust
let array: [u32; 5] = [1, 2, 3, 4, 5];

println!("\n enter an array index!");

let mut index = String::new();

io::stdin()
    .read_line(&mut index)
    .expect("Failed to read line.");

let index: usize = index
    .trim()
    .parse()
    .expect("Index entered was not a number.");

let element = array[index];

println!("The value of the elemenet at index {index} is: {element}");
```
</details>

---