// Compound data types in Rust
// tuple, array, slice, struct, enum & strings(slice string)


fn main() {
    // arrays
    let numbers: [i32; 5] = [1, 2, 3, 4, 5];
    println!("numbers = {:?}", numbers);

    let fruits: [&str; 3] = ["apple", "banana", "cherry"];
    println!("fruits = {:?}", fruits);
    println!("first fruit = {}", fruits[0]);
    println!("second fruit = {}", fruits[1]);
    println!("third fruit = {}", fruits[2]);

    // tuples
    let person: (&str, i32, &str) = ("Alice", 30, "Engineer");
    println!("person = {:?}", person);

    let (name, age, job) = person; // destructuring the tuple
    println!("name = {}, age = {}, job = {}", name, age, job);

    //slices
    let numbers_slice: &[i32] = &numbers[1..4]; // slice
    println!("numbers_slice = {:?}", numbers_slice);

    let numbers_slice2: &[i32] = &[0,1,2,3,4]; // slice from index 0 to end
    println!("numbers_slice2 = {:?}", numbers_slice2);

    let fruits_slice :&[&str] = &["banana", "cherry"]; // slice
    println!("fruits_slice = {:?}", fruits_slice);

    // string slices
    let string_slice: &str = "Hello, Rust!";
    println!("string_slice = {}", string_slice);

    // string vs string slice
    let string: String = String::from("Hello, Rust!");
    let string_slice2: &str = &string; // string slice from String
    println!("string = {}, string_slice2 = {}", string, string_slice2);

    let mut mutableString: String = String::from("Hello, Rust!");
    mutableString.push_str(" Welcome to Rust!"); // modifying the String
    println!("modified string = {}", mutableString);
    
    let mut mutableArray: [i32; 5] = [1, 2, 3, 4, 5];
    mutableArray[0] = 10; // modifying the array
    println!("modified array = {:?}", mutableArray);


    // structs
    struct Person {
        name: String,
        age: u32,
    }
    let person1 = Person {
        name: String::from("Alice"),
        age: 30,
    };
    println!("person1 = {{ name: {}, age: {} }}", person1.name, person1.age);


    // enums
    enum Color {
        Red,
        Green,
        Blue,
    }
    let color1 = Color::Red;
    match color1 {
        Color::Red => println!("Color is Red"),
        Color::Green => println!("Color is Green"),
        Color::Blue => println!("Color is Blue"),
    }

    // b - &str string slice, String - heap allocated string
    let string_slice3: &str = "Hello, Rust!";
    let string2: String = String::from("Hello, Rust!");
    println!("string_slice3 = {}, string2 = {}", string_slice3, string2);

    // stack allocated string slice, heap allocated String
    let stack_string: &str = "Hello, Rust!";
    let heap_string: String = String::from("Hello, Rust!");
    println!("stack_string = {}, heap_string = {}", stack_string, heap_string);
    let slice_from_heap: &str = &heap_string; // string slice from heap allocated String
    println!("slice_from_heap = {}", slice_from_heap);
    let slice_from_stack: &str = stack_string; // string slice from stack allocated string
    println!("slice_from_stack = {}", slice_from_stack);
    let slice_from_heap2: &str = &heap_string[0..5]; // string slice from heap allocated String
    println!("slice_from_heap2 = {}", slice_from_heap2);
    let slice_from_stack2: &str = &stack_string[0..5]; // string slice from stack allocated string
    println!("slice_from_stack2 = {}", slice_from_stack2);
}


fn print() {
    println!("Hello, world!");
}