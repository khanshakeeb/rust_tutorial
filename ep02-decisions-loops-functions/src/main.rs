fn main() {
    // println!("Hello, Episode 2!");

    // let marks:u32 =  50; // u32: an unsigned integer, cannot be negative
    // println!("marks is {marks}");
    // let result = if marks >= 60 {
    //     println!("You passed with A Grade!");
    //     "A"
    // } else if marks >= 50 {
    //     println!("You passed with B Grade!");
    //     "B"
    // } else {
    //     println!("You failed!");
    //     "F"
    // };

    // println!("result is {result}");
    print_label(10, "Hello");

    // ########## Examples from the Episode 2 slides ##########
    // To run one, remove the // in front of its code lines, then: cargo run -p ep02-decisions-loops-functions
    // Try one example at a time.

    // ===== 1. Decisions: if and else =====
    // Output: Pass

    // let marks: u8 = 72; // 0 to 100
    // if marks >= 50 {
    //     println!("Pass");
    // } else {
    //     println!("Fail");
    // }

    // ===== 2. More choices: else if =====
    // Output: Grade B

    // let marks: u8 = 72; // 0 to 100
    // if marks >= 80 {
    //     println!("Grade A");
    // } else if marks >= 60 {
    //     println!("Grade B");
    // } else {
    //     println!("Try again");
    // }

    // ===== 3. The condition must be a bool =====
    // DOES NOT COMPILE. Fix: if score > 0

    // let score: u8 = 5; // never negative
    // if score {
    //     println!("You scored!");
    // }

    // ===== 4. if can give you a value =====
    // Output: Pass

    // let marks: u8 = 72; // 0 to 100
    // let result = if marks >= 50 { // &str
    //     "Pass"
    // } else {
    //     "Fail"
    // };
    // println!("{result}");

    // ===== 5. loop: stop with break =====
    // Output: Try 1, Try 2, Try 3

    // let mut tries: u8 = 0; // small count
    // loop {
    //     tries += 1;
    //     println!("Try {tries}");
    //     if tries == 3 {
    //         break;
    //     }
    // }

    // ===== 6. while: stop when false =====
    // Output: 3, 2, 1, Go!

    // let mut count: u8 = 3; // small count
    // while count > 0 {
    //     println!("{count}");
    //     count -= 1;
    // }
    // println!("Go!");

    // ===== 7. for: 1..5 stops before 5 =====
    // Output: 1, 2, 3, 4

    // for n in 1..5 {
    //     println!("{n}");
    // }

    // ===== 8. for: 1..=5 includes 5 =====
    // Output: 1, 2, 3, 4, 5

    // for n in 1..=5 {
    //     println!("{n}");
    // }

    // ===== 9. for: a list gives one item at a time =====
    // Output: Lahore, Multan

    // for city in ["Lahore", "Multan"] {
    //     println!("{city}");
    // }

    // ===== 10. Skip or stop a loop: continue and break =====
    // Output: 1, 2, 4

    // for n in 1..=6 {
    //     if n == 3 {
    //         continue;
    //     }
    //     if n == 5 {
    //         break;
    //     }
    //     println!("{n}");
    // }

    // ===== 11. Functions: a named block of code =====
    // Also uncomment function 11 below main.
    // Output: The measurement is: 5h

    // print_labeled_measurement(5, 'h');

    // ===== 12. Give a value back =====
    // Also uncomment function 12 below main.
    // Output: total is 8

    // let total = add(5, 3); // i32, because add gives back an i32
    // println!("total is {total}");

    // ===== 13. Numbers, bool, char: copied =====
    // Also uncomment function 13 below main.
    // Output: value is 5, then 5

    // let hours: u8 = 5; // 0 to 24
    // show(hours);
    // println!("{hours}"); // hours still works

    // ===== 14. String, Vec: moved =====
    // Also uncomment function 14 below main.
    // DOES NOT COMPILE: name was moved away. More in Episode 3.

    // // String: text that can grow
    // let name = String::from("Ali");
    // greet(name);
    // println!("{name}");

    // ===== 15. Scope: where a variable lives =====
    // DOES NOT COMPILE: street is gone after the inner }.
    // Fix: remove the last println!

    // let city = "Lahore"; // fixed text
    // {
    //     let street = "Mall Road"; // text
    //     println!("{street}, {city}");
    // }
    // println!("{street}");
}


fn print_label(value: i32, label: &str) {
    println!("value is {value}, label is {label}");
}

// let name = (name=="Sara")? "A": "B"
// if (i=0; i<10; i++) { println!("i is {i}"); }

// ########## Functions for the slide examples ##########

// ===== Function 11 =====

// fn print_labeled_measurement(value: i32, unit_label: char) {
//     println!("The measurement is: {value}{unit_label}");
// }

// ===== Function 12 =====
// The last line has no ; so it is the value you get back.
// With a ; it does not compile: expected i32, found ()

// fn add(a: i32, b: i32) -> i32 {
//     a + b
// }

// ===== Function 13 =====

// fn show(value: u8) {
//     println!("value is {value}");
// }

// ===== Function 14 =====

// fn greet(text: String) {
//     println!("Hello {text}");
// }

// ===== Exercise: find three mistakes =====
// It should print 2, 4, 6, 8, 10 and then "Last number: 5".
// Hint: the compiler finds only two. You must find the third by reading.
// To try it, replace everything in this file with this code.

// fn main() {
//     for n in 1..5 {
//         println!("{}", double(n));
//     }
//     println!("Last number: {n}");
// }
//
// fn double(x: i32) -> i32 {
//     x * 2;
// }
