// if else control flows

fn main() {
    let age: u16 = 18;
    if age >= 18 {
        println!("You are allowed to vote.");
    } else {
        println!("You are a minor.");
    }

    // Example of if - else if - else control flow
    let number: i16 = 6;
    if number % 4 == 0 {
        println!("Number is divisible by 4");
    } else if number % 3 == 0 {
        println!("Number is divisible by 3");
    } else if number % 2 == 0 {
        println!("Number is divisible by 2");
    } else {
        println!("Number is not divisible by 4, 3, or 2");
    }

    // match control flow
    let number: i32 = 13;
    match number {
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("Three"),
        4 => println!("Four"),
        5 => println!("Five"),
        6 => println!("Six"),
        7 => println!("Seven"),
        8 => println!("Eight"),
        9 => println!("Nine"),
        10 => println!("Ten"),
        _ => println!("Number is not between 1 and 10"),
    }

    // match control flow with ranges
    let number: i32 = 15;
    match number {
        1..=10 => println!("Number is between 1 and 10"),
        11..=20 => println!("Number is between 11 and 20"),
        _ => println!("Number is not between 1 and 20"),
    }

    // match control flow with multiple patterns
    let number: i32 = 25;
    match number {
        1 | 2 | 3 => println!("Number is 1, 2, or 3"),
        4 | 5 | 6 => println!("Number is 4, 5, or 6"),
        _ => println!("Number is not between 1 and 6"),
    }

    // match control flow with destructuring
    let point = (3, 5);
    match point {
        (0, 0) => println!("Point is at the origin"),
        (x, 0) => println!("Point is on the x-axis at x = {}", x),
        (0, y) => println!("Point is on the y-axis at y = {}", y),
        (x, y) => println!("Point is at ({}, {})", x, y),
    }

    // match control flow with guards
    let number: i32 = 7;
    match number {
        n if n < 0 => println!("Number is negative"),
        n if n == 0 => println!("Number is zero"),
        n if n > 0 => println!("Number is positive"),
        _ => println!("Number is not a valid integer"), 
    }

    // match control flow with enums
    enum Direction {
        Up,
        Down,
        Left,
        Right,
    }

    let direction = Direction::Up;
    match direction {
        Direction::Up => println!("Direction is Up"),
        Direction::Down => println!("Direction is Down"),
        Direction::Left => println!("Direction is Left"),
        Direction::Right => println!("Direction is Right"), 
    }

    // match control flow with Option enum
    let number: Option<i32> = Some(5);
    match number {
        Some(n) => println!("Number is {}", n),
        None => println!("Number is None"),
    }
}
