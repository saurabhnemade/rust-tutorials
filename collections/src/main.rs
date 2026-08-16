// collections

use std::collections::HashMap;

struct User {
    name: String,
    age: i16
}

fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    println!("i32 vector: {:?}", v);

    let mut v1: Vec<i32> = vec![1, 2, 3];
    v1.push(4);

    println!("i32 {:?}", v1);

    let mut users: Vec<User> = vec![];
    let user1 = User{
        name: String::from("Saurabh"),
        age: 18
    };
    users.push(user1);

    println!("users size {:?}", users.len());

    println!("user at 0 index name {:?}", users.get(0).unwrap().name);
    println!("user at 0 index age {:?}", users.get(0).unwrap().age);

    println!("v1 3rd position {:?}", v1.get(3).unwrap());

    let mut utf_hello_hindi = String::from("नमस्ते!");
    println!("Utf8 string {}", utf_hello_hindi);

    utf_hello_hindi.push_str(" दिल से ❤️ ");

    println!("manipulated string {}", utf_hello_hindi);

    // hashmap
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    println!("scores {:?}", scores);

    for (key, value) in &scores {
        println!("{key}: {}", value);
    }
}
