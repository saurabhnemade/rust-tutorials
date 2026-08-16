// References and Borrowing in Rust
// Safety and Performance in Rust

// mutable references allow you to change the value of a variable through a reference, but you can only have one mutable reference to a particular piece of data in a particular scope. This prevents data races at compile time.
// immutable references allow you to read the value of a variable through a reference, but you cannot change the value of the variable through an immutable reference. You can have multiple immutable references to a particular piece of data in a particular scope, but you cannot have both mutable and immutable references to the same piece of data in the same scope. This prevents data races at compile time.

fn main() {
    let x: i32 = 5; // x owns the value 5
    let y: &i32 = &x; // y is an immutable reference to x
    println!("Value of x: {}", x); // This line is valid because x owns the value 5
    println!("Value of y: {}", y); // This line is valid because y is an immutable reference to x

    // *y +=1; // This line would cause a compile-time error because y is an immutable reference to x and cannot be used to change the value of x

    let mut z: i32 = 10; // z owns the value 10
    let w: &mut i32 = &mut z; // w is a mutable reference to z
    *w += 1; // This line is valid because w is a mutable reference to z and can be used to change the value of z
    println!("Value of z: {}", z); // This line is valid because z owns the value 11

    // bank account example
    let mut account = BankAccount::new(String::from("Saurabh"), 100.0); // account owns the BankAccount value
    account.deposit(50.0); // This line is valid because account owns the BankAccount value and can be used to change the value of
    account.withdraw(30.0).unwrap(); // This line is valid because account owns the BankAccount value
    println!("Balance of account: {}", account.get_balance()); // This line is valid because account owns the BankAccount value
    println!("Owner of account: {}", account.get_owner()); // This line is valid because account owns the BankAccount value
}


struct BankAccount {
    owner: String,
    balance: f64
}

impl BankAccount {
    fn new(owner: String, balance: f64) -> BankAccount {
        BankAccount { owner, balance }
    }

    fn get_owner(&self) -> &String {
        &self.owner
    }

    fn deposit(&mut self, amount: f64) {
        self.balance += amount;
    }

    fn withdraw(&mut self, amount: f64) -> Result<f64, String> {
        if self.balance >= amount {
            self.balance -= amount;
            Ok(amount)
        } else {
            Err(String::from("Insufficient funds"))
        }
    }

    fn get_balance(&self) -> f64 {
        self.balance
    }
}