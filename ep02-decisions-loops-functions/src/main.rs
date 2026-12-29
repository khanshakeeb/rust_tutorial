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
}


fn print_label(value: i32, label: &str) {
    println!("value is {value}, label is {label}");
}

// let name = (name=="Sara")? "A": "B"
// if (i=0; i<10; i++) { println!("i is {i}"); }