// Shadowing



fn main() {
    let x = 5; // x is an immutable variable that owns the value 5
    println!("Value of x: {}", x); // This line is valid because x owns the value 5
    let x = x + 1; // x is shadowed by a new variable that owns the value 6
    {
        let x = x * 2; // x is shadowed by a new variable that owns the value 12
        println!("Value of x in inner scope: {}", x); // This line is valid because x owns the value 12 in the inner scope
    }
    println!("Value of x in outer scope: {}", x); // This line is valid because x owns the value 6 in the outer scope

    let spaces = "   "; // spaces is an immutable variable that owns the value "   "
    let spaces = spaces.len(); // spaces is shadowed by a new variable that owns the value 3
    println!("Number of spaces: {}", spaces); // This line is valid because spaces owns the value 3
}
