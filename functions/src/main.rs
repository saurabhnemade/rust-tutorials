
struct ApiConfig {
    name: String,
    version: String,
    endpoint: String,
}

// Entry type function
fn main() {
    println!("functions demo in rust");
    hello_world();
    tell_height(1.75);
    exam_marks(85);
    exam_marks(90);
    exam_marks(39);
    human_id("Alice", 30);
    let bmi = bmi_calculate(70.0, 1.75);
    println!("BMI is: {:.2}", bmi);
    let result = add(5, 10);
    println!("The sum of 5 and 10 is: {}", result);
    println!("The sum of 5 and 10 is: {}", add(5, 10));

    let product = multiply(4, 5);
    println!("The product of 4 and 5 is: {}", product);
    println!("The product of 4 and 5 is: {}", multiply(4, 5));
    let division_result = divide(10, 2);
    match division_result {
        Some(result) => println!("The result of division is: {}", result),
        None => println!("Division by zero is not allowed."),
    }

    let config = ApiConfig {
        name: String::from("My API"),
        version: String::from("1.0"),
        endpoint: String::from("https://api.example.com"),
    };
    println!("API Config: name = {}, version = {}, endpoint = {}", config.name, config.version, config.endpoint);


    // Block expression
    let _computed_result: i32 = {
        let a: i32 = 10;
        let b: i32 = 20;
        a + b // last expression is returned. return keyword is optional
    };
    println!("Computed result: {}", _computed_result);
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

// snake case naming is allowed
fn hello_world() {
    println!("Hello, world!");
}

fn tell_height(height: f32) {
    println!("Height is: {} meters", height);
}

fn exam_marks(marks: u32) {
    if marks >= 90 {
        println!("Grade: A");
    } else if marks >= 80 {
        println!("Grade: B");
    } else if marks >= 70 {
        println!("Grade: C");
    } else if marks >= 60 {
        println!("Grade: D");
    } else {
        println!("Grade: F");
    }
}

fn human_id(name: &str, age: u32) {
    println!("Name: {}, Age: {}", name, age);
}

fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None // return None if division by zero
    } else {
        Some(a / b) // return Some(result) if valid division
    }
}

fn bmi_calculate(weight: f64, height: f64) -> f64 {
    weight / (height * height)
}