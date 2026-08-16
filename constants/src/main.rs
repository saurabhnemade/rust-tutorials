// constants

const MAX_POINTS: u32 = 100_000; // constants are immutable by default and must be declared with an explicit type
const PI: f64 = 3.14159; // constants can be declared with any type, including floating-point types
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3; // constants can be declared with expressions

fn main() {
    const FUNCTIONAL_CONSTANT: u32 = 10; // constants can be declared inside functions as well
    println!("Maximum points: {}", MAX_POINTS);
    println!("Test constant: {}", FUNCTIONAL_CONSTANT);
    println!("Value of PI: {}", PI);
    println!("Three hours in seconds: {}", THREE_HOURS_IN_SECONDS);
}
