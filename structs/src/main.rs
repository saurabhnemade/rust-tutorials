// structs

struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

impl User {
    fn new(username: String, email: String) -> User {
        User {
            username,
            email,
            sign_in_count: 1,
            active: true,
        }
    }

    fn get_username(&self) -> &String {
        &self.username
    }

    fn get_email(&self) -> &String {
        &self.email
    }

    fn set_email(&mut self, email: String) {
        self.email = email;
    }
}

struct Book {
    title: String,
    author: String,
    pages: u32,
    available: bool,
}

impl Book {
    fn new(title: String, author: String, pages: u32) -> Book {
        Book {
            title,
            author,
            pages,
            available: true,
        }
    }

    fn get_title(&self) -> &String {
        &self.title
    }

    fn get_author(&self) -> &String {
        &self.author
    }

    fn get_pages(&self) -> u32 {
        self.pages
    }

    fn is_available(&self) -> bool {
        self.available
    }
}

fn main() {
    println!("Hello, world!");
    let mut user = User::new(String::from("saurabh"), String::from("saurabh@nemade.eu"));
    println!("Username: {}", user.get_username());
    let book = Book::new(String::from("The Rust Programming Language"), String::from("Steve Klabnik and Carol Nichols"), 500);
    println!("Title: {}", book.get_title());
    println!("Author: {}", book.get_author());
    println!("Pages: {}", book.get_pages());
    println!("Available: {}", book.is_available());
    println!("Email: {}", user.get_email());
    user.set_email(String::from("saurabh2@nemade.eu"));
    println!("Updated Email: {}", user.get_email());
    println!("Sign in count: {}", user.sign_in_count);
    println!("Active: {}", user.active);

    let user2 = User {
        username: String::from("saurabh2"),
        email: String::from("saurabh@agnt.dev"),
        sign_in_count: 2,
        active: false,
    };
    println!("Username: {}", user2.get_username());
    println!("Email: {}", user2.get_email());
    println!("Sign in count: {}", user2.sign_in_count);
    println!("Active: {}", user2.active);


    // copying the values of user to user3 using struct update syntax
    let user3 = User {
        username: String::from("saurabh3"),
        ..user
    };
    println!("Username: {}", user3.get_username());
    println!("Email: {}", user3.get_email());
    println!("Sign in count: {}", user3.sign_in_count);
    println!("Active: {}", user3.active);

    // tuple structs
    struct Color(i32, i32, i32);
    struct Point(i32, i32, i32);

    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    let white = Color(255, 255, 255);
    let point = Point(10, 20, 30);

    println!("Black: ({}, {}, {})", black.0, black.1, black.2);
    println!("Origin: ({}, {}, {})", origin.0, origin.1, origin.2);
    println!("White: ({}, {}, {})", white.0, white.1, white.2);
    println!("Point: ({}, {}, {})", point.0, point.1, point.2);

    // unit-like structs
    struct AlwaysEqual;
    
    let subject: AlwaysEqual = AlwaysEqual;
}
