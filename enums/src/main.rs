use crate::Currency::Coin;

#[derive(Debug)]
enum IpAddrKind {
    V4(String),
    V6(String),
}

// struct IpAddr {
//     kind : IpAddrKind,
//     address : String,
// }

enum Message {
    QuitMessage,
    Move {x:i32,y:i32},
    Message (String),
    Color(i32,i32,i32),
}

struct Quit;
struct Movedata {
    x : i32,
    y : i32,
}
#[derive(Debug)]
struct WriteMessage((String));
#[derive(Debug)]
struct ChangeColor(i32,i32,i32);


// using Options
enum Option<T> {
    Some(T),
    None,
}

enum Currency {
    Coin,
    Rupee,
    Nickle,
    Vals,
}

fn main() {
    let four = IpAddrKind::V4(String::from("127.0.0.1"));
    let six = IpAddrKind::V6(String::from("::1"));
    println!("{:?}",four);
    println!("{:?}",six);

    let moved = Movedata {
        x : 345,
        y : 456,
    };
    println!("Data is Moved {} ",moved.x);
    println!("Data is Moved {} ",moved.y);

    let writes = WriteMessage (String::from("Hello Mohit"));
    println!("I am Writting {:?}",writes);
    let colors = ChangeColor (23,32,55);
    println!("I am Writting {:?}",colors);

    // Using Options
    let some_number = Some(45);
    let absent_number: Option<i32> = Option::None;

    match some_number {
        Some(v) => println!("Got {} ",v),
        None => println!("No value"),
    }
    // let home = IpAddr {
    //     kind : IpAddrKind::V4,
    //     address : String::from("I am Ip adress 4"),
    // };
    // println!();
    // println!("Type of adress is {} ",home.address);
    // println!();
    // let loop_back = IpAddr {
    //     kind : IpAddrKind::V6,
    //     address : String::from("I am Ip adress ::1"),
    // };
    // println!("Type of adress is {} ",loop_back.address);

    println!("{}",matching(Coin));
}

// match for enums
fn matching (coin: Currency) -> u32{
    match coin{
        Currency::Coin => 1,
        Currency::Nickle => 5,
        Currency::Rupee => 45,
        Currency::Vals => 34,
    }
}