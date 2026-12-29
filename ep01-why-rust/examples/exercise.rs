// Episode 01 exercise: find two mistakes
//
// Run: cargo run -p ep01-why-rust --example exercise
//
// This is the fixed code. To see each error, swap the WRONG and FIX lines.
// With both mistakes in place, Rust shows the `city` error first.
// The `age` error appears only after you fix `city`.

fn main() {
    let name = "Sara";

    // MISTAKE 1: 300 is too big for a u8
    // Error: literal out of range for `u8`
    // Why:   a u8 is 1 byte, so it only holds 0 to 255.
    // WRONG: let age: u8 = 300;
    let age: u8 = 30; // FIX: use a real age that fits in a u8

    // MISTAKE 2: city is locked (immutable)
    // Error: E0384, cannot assign twice to immutable variable `city`
    // Why:   variables cannot change unless we write `mut`.
    // WRONG: let city = "Karachi";
    let mut city = "Karachi"; // FIX: add `mut`
    city = "Lahore";

    // Rust still gives a warning: "Karachi" is replaced before we ever use it.
    // A warning does not stop the program. An error does.

    println!("{name} is {age} years old and lives in {city}");
    // Output: Sara is 30 years old and lives in Lahore
}
