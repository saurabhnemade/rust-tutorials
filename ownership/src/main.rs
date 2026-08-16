// Ownership, Borrowing, References and Lifetimes in Rust


// Ownership rules
// 1. Each value in Rust has a variable that’s called its owner.
// 2. There can only be one owner at a time.
// 3. When the owner goes out of scope, the value will be dropped.

fn main() {
    // Example : Each variable owns its value and when it goes out of scope, the value is dropped.
    let s1 = String::from("Saurabh"); // s1 owns the String value
    let s2 = s1; // Ownership of the String value is moved to s2
    // println!("{}", s1); // This line would cause a compile-time error because s1 no longer owns the value.
    println!("{}", s2); // This line is valid because s2 owns the value.

    println!("Length of s2: {}", calculate_length(&s2)); // Borrowing s2 to calculate its length

    // When s2 goes out of scope, the String value will be dropped.
    let s3 = String::from("Hello, Rust!"); // s3 owns the String value
    let len = calculate_length(&s3); // Borrowing s3 to calculate its length
    println!("Length of s3: {}", len); // This line is valid because we borrowed s3, not moved it.
} // s3 goes out of scope here, and the String value will be dropped.

fn calculate_length(s: &String) -> usize {
    s.len() // Return the length of the string
}
