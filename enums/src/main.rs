enum IpAddrKind {
    V4,
    V6,
}

struct IpAddr {
    kind: IpAddrKind,
    address: String,
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn main() {
    println!("Hello, world!");

    // Example usage of the IpAddrKind enum
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;

    // Example usage of the IpAddr enum
    let home = IpAddr { kind: IpAddrKind::V4, address: String::from("127.0.0.1") };
    let loopback = IpAddr { kind: IpAddrKind::V6, address: String::from("::1") };

    // Example usage of the route function
    route(home.kind);
    route(loopback.kind);

    // Example usage of the Message enum
    let quit = Message::Quit;
    let move_message = Message::Move { x: 10, y: 20 };
    let write_message = Message::Write(String::from("Hello, world!"));
    let change_color_message = Message::ChangeColor(255, 0, 0);

    println!("{}", message_to_string(quit));
    println!("{}", message_to_string(move_message));
    println!("{}", message_to_string(write_message));
    println!("{}", message_to_string(change_color_message));

    collect_coins(Coin::Penny);
    collect_coins(Coin::Nickel);
    collect_coins(Coin::Dime);
    collect_coins(Coin::Quarter);

}

fn route(ip_kind: IpAddrKind) {
    match ip_kind {
        IpAddrKind::V4 => println!("Routing to IPv4 address"),
        IpAddrKind::V6 => println!("Routing to IPv6 address"),
    }
}

fn collect_coins(coin: Coin) {
    match coin {
        Coin::Penny => println!("You collected a penny!"),
        Coin::Nickel => println!("You collected a nickel!"),
        Coin::Dime => println!("You collected a dime!"),
        Coin::Quarter => println!("You collected a quarter!"),
    }
} 

fn message_to_string(message: Message) -> String {
    match message {
        Message::Quit => String::from("Quit"),
        Message::Move { x, y } => format!("Move to ({}, {})", x, y),
        Message::Write(text) => format!("Write: {}", text),
        Message::ChangeColor(r, g, b) => format!("Change color to ({}, {}, {})", r, g, b),
    }
}
