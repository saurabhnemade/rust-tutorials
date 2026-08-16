// Loops


fn main() {
    // Loop keyword
    let mut counter = 0; // counter is a mutable variable that owns the value 0
    let result = loop { // loop is an infinite loop that will run until it is broken
        counter += 1; // increment the counter by 1
        if counter == 10 { // if the counter is equal to 10
            break counter * 2; // break the loop and return the value of counter * 2
        }
    };
    println!("The result is {}", result); // print the result

    // loop labels
    let mut count = 0; // count is a mutable variable that owns the value 0
    'counting_up: loop { // counting_up is a loop label that can be used to break out of the loop
        println!("count = {}", count); // print the value of count
        let mut remaining = 10; // remaining is a mutable variable that owns the value 10
        loop { // inner loop
            println!("remaining = {}", remaining); // print the value of remaining
            if remaining == 9 { // if remaining is equal to 9
                break; // break the inner loop  
            }
            if count == 2 { // if count is equal to 2
                break 'counting_up; // break the outer loop
            }
            remaining -= 1; // decrement remaining by 1
        }
        count += 1; // increment count by 1
    }
    println!("End count = {}", count); // print the value of count


    // while loop
    let mut number = 3; // number is a mutable variable that owns the value 3
    while number != 0 { // while number is not equal to 0
        println!("{}!", number); // print the value of number
        number -= 1; // decrement number by 1
    }
    println!("LIFTOFF!!!"); // print LIFTOFF!!!

    // For loop
    let a = [10, 20, 30, 40, 50]; // a is an array that owns the values 10, 20, 30, 40, and 50
    let b = ["a", "b", "c", "d", "e"]; // b is an array that owns the values "a", "b", "c", "d", and "e"

    for element in a { // for loop that iterates over the elements of a
        println!("the value is: {}", element); // print the value of element
    }
    for element in b { // for loop that iterates over the elements of b
        println!("the value is: {}", element); // print the value of element
    }
}
