// Episode 2 exercise: find three mistakes
//
// Run it with:
//   cargo run -p ep02-decisions-loops-functions --example exercise
//
// It should print 2, 4, 6, 8, 10 and then "Last number: 5".
// The compiler finds only mistakes 2 and 3. You find mistake 1 by reading.
// ==========
// Problem:
// fn main() {
//  for n in 1..5 {
//     println!("{}", double(n));
//  }
//     println!("Last number: {n}");
// }
 
// fn double(x: i32) -> i32 {
//     x * 2;
// }
//============

fn main() {
    let last = 5; // FIX 2: made outside the loop, so it still lives after the loop

    // MISTAKE 1: the loop stops too early (no compiler error!)
    // Why:   1..5 stops before 5, so 10 is never printed.
    // WRONG: for n in 1..5 {
    for n in 1..=last { // FIX 1: ..= includes the last number
        println!("{}", double(n));
    }

    // MISTAKE 2: n is used outside the loop
    // Error: E0425, cannot find value `n` in this scope
    // Why:   n lives only until the closing } of the for loop.
    // WRONG: println!("Last number: {n}");
    println!("Last number: {last}");
}

// MISTAKE 3: the ; after x * 2
// Error: E0308, mismatched types: expected `i32`, found `()`
// Why:   the last line without ; is the value you give back.
// WRONG: x * 2;
fn double(x: i32) -> i32 {
    x * 2 // FIX 3: remove the ;
}
