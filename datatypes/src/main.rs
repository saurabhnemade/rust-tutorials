// Primitive data types in Rust
// int, float, bool, char, tuple, array

// Integers
// i8, i16, i32, i64, i128 - signed integers
// u8, u16, u32, u64, u128 - unsigned integers

fn main() {
    let x : i32 = -42;
    let y : u64 = 100;
    println!("x = {}, y = {}", x, y);
    // i32 (32 bits) and i64 (64 bits) are the most commonly used integer types in Rust.
    // range : i32 -2,147,483,648 to 2,147,483,647
    // range : u64 0 to 9,223,372,036,854,775,807

    let e: i32 = 2_147_483_647; // max value for i32
    let i: u64 = 9_223_372_036_854_775_807; // max value for u64
    println!("e = {}, i = {}", e, i);

    // floats
    let f: f32 = 3.14; // 32-bit floating point number
    let g: f64 = 2.718281828459045; // 64-bit floating point number
    println!("f = {}, g = {}", f, g);

    // boolean
    let is_rust_fun: bool = true;
    let is_rust_hard: bool = false;
    println!("Is Rust fun? {}, Is Rust hard? {}", is_rust_fun, is_rust_hard);

    // char
    let letter: char = 'R';
    let emoji: char = '🚀';
    println!("letter = {}, emoji = {}", letter, emoji);

    // tuple
    let tup: (i32, f64, char) = (42, 3.14, 'R');
    let (a, b, c) = tup; // destructuring the tuple
    println!("a = {}, b = {}, c = {}", a, b, c);

    // array
    let arr: [i32; 5] = [1, 2, 3, 4, 5]; // array of 5 integers
    println!("arr = {:?}", arr);
}
