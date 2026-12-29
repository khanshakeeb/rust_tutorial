// Episode 01 exercise: find two mistakes
//
// Run: cargo run -p ep01-why-rust --example exercise
//
// This is the fixed code. To see each error, swap the WRONG and FIX lines.
// With both mistakes in place, Rust shows the `city` error first.
// The `age` error appears only after you fix `city`.

fn main() {
    let name = "Sara"; //Fixed length string literal, stored in the binary

    // Note:
    // Signed vs. Unsigned in Rust
    // Rust makes this very easy to spot by using i (integer) for signed types and u (unsigned) for positive-only types:
    // • Signed integers (i8, i16, i32, i64, i128, isize). These can go negative. For example, an i8 ranges from -128 to 127.
    // • Unsigned integers (u8, u16, u32, u64, u128, usize). These start at 0 and cannot go negative. For example, a u8 ranges from 0 to 255.
    
    let age: u8 = 30; // FIX: use a real age that fits in a u8, u8: an age is never negative
    

    let mut city = "Karachi"; // FIX: add `mut`
    city = "Lahore";

    println!("{name} is {age} years old and lives in {city}");
    // Output: Sara is 30 years old and lives in Lahore
}
