fn main() {
    println!("Hello, Episode 3!");

    // ########## Examples from the Episode 3 slides ##########
    // To run one, remove the // in front of its code lines, then: cargo run -p ep03-ownership
    // Try one example at a time.

    // ===== 1. String: text that can grow =====
    // Output: Ali Khan

    // // String: the text will grow
    // let mut name = String::from("Ali");
    // name.push_str(" Khan");
    // println!("{name}");

    // ===== 2. Rule 3: the owner ends, memory is freed =====
    // Output: Lahore

    // {
    //     // String: text on the heap
    //     let city = String::from("Lahore");
    //     println!("{city}");
    // } // city ends here, Rust frees the memory

    // ===== 3. Move: a new owner =====
    // Output: Hello

    // // String: text on the heap
    // let s1 = String::from("Hello");
    // let s2 = s1; // String: s2 owns it now
    // println!("{s2}");

    // ===== 4. Read the error: value moved =====
    // DOES NOT COMPILE: E0382, borrow of moved value: `s1`
    // Fix: print s2, or make a clone

    // let s1 = String::from("Salam");
    // let s2 = s1;
    // println!("{s1}");

    // ===== 5. Copy: numbers do not move =====
    // Output: 5 5

    // let a: u8 = 5; // never negative
    // let b = a; // u8: a copy of a
    // println!("{a} {b}");

    // ===== 6. Clone: a real second copy =====
    // Output: Hello Hello

    // // String: text on the heap
    // let s1 = String::from("Hello");
    // let s2 = s1.clone(); // String: own copy
    // println!("{s1} {s2}");

    // ===== 7. The cafe table: a Vector grows on the heap =====
    // capacity is the number of seats, len is the number of friends.
    // Output: 4 friends, 4 seats
    // Output: 6 friends, 8 seats

    // let mut table = vec![1, 2, 3, 4]; // Vec<i32>: a table for four
    // println!("{} friends, {} seats", table.len(), table.capacity());
    // table.push(5); // the table is full, so Rust finds a bigger one
    // table.push(6);
    // println!("{} friends, {} seats", table.len(), table.capacity());

    // ===== 8. Array: fixed size, copied =====
    // Output: 10
    // Output: [10, 20, 30] [10, 20, 30]

    // let a: [i32; 3] = [10, 20, 30]; // three numbers, cannot grow
    // let b = a; // [i32; 3]: a copy of a
    // println!("{}", a[0]);
    // println!("{a:?} {b:?}"); // :? prints a whole list

    // ===== 9. Vector: can grow, moved =====
    // Output: 10
    // Output: [10, 20, 30, 40]

    // let mut v: Vec<i32> = vec![10, 20, 30]; // a list that can grow
    // v.push(40);
    // println!("{}", v[0]);
    // let w = v; // Vec<i32>: w owns it now, v cannot be used
    // println!("{w:?}");

    // ===== 10. String: get the first letter =====
    // s[0] is an error for a String.
    // Output: Some('A')

    // let s = String::from("Ali");
    // println!("{:?}", s.chars().next()); // Some means: there is a letter

    // ===== 11. A function can take ownership =====
    // Also uncomment function 11 below main.
    // DOES NOT COMPILE: E0382, name was moved into greet.
    // Fix: remove the last println!

    // // String: text on the heap
    // let name = String::from("Ali");
    // greet(name);
    // println!("{name}");

    // ===== 12. Give the ownership back =====
    // Also uncomment function 12 below main.
    // Output: Salam Ali
    // Output: Bye Ali

    // // String: text on the heap
    // let name = String::from("Ali");
    // let back = greet_and_return(name); // String
    // println!("Bye {back}");
}

// ########## Functions for the slide examples ##########

// ===== Function 11 =====

// fn greet(text: String) {
//     println!("Salam {text}");
// } // text ends here, "Ali" is freed

// ===== Function 12 =====
// On the slide this is also called greet. Two functions cannot have the same name.

// fn greet_and_return(text: String) -> String {
//     println!("Salam {text}");
//     text
// }

// ===== Exercise: find three mistakes =====
// It should print:
//   Sara, Sara, 31
//   Hello Sara
//   Bye Sara
// Two mistakes stop the program. One is a clone that is not needed.
// Hint: the compiler finds only two. For the third, look at the type.
// To try it, replace everything in this file with this code.

// fn main() {
//     let name = String::from("Sara"); // can grow
//     let age: u8 = 30; // never negative
//     let friend = name; // String
//     let next = age.clone() + 1; // u8
//     println!("{name}, {friend}, {next}");
//     greet(friend);
//     println!("Bye {friend}");
// }
//
// fn greet(text: String) {
//     println!("Hello {text}");
// }
