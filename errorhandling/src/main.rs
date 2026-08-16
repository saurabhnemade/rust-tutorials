// error handling approaches in rust


    // approcach 1
    // enum Option<T> { // Defining the generic option type
    //     Some(T), // represents a value
    //     None, // no value
    // }

    // approach 2
    // enum Result<T, E> { // define generic type
    //     OK(T), // 
    //     Err(E)
    // }

fn main() {
    match divide(100.0, 2.0){
        Some(x) => println!("{}", x),
        None => println!("cannot divide by 0")
    }

    match divide(100.0, 0.0){
        Some(x) => println!("{}", x),
        None => println!("cannot divide by 0")
    }
}

fn divide(numerator: f64, denominator: f64) -> Option<f64> {
    if denominator == 0.0 {
        None
    } else {
        Some(numerator / denominator)
    }
}