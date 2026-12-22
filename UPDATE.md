# Rust Learning Update thingy

### 📅 21/12/2026 - printing, mutable & immutable, associated functions, referencing, shadowing
* **Goal:** Understand the most basic of things from Rust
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
