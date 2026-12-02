#[derive(Debug)]
enum IpAddrKind {
    V4(String),
    V6(String),
}

// struct IpAddr {
//     kind : IpAddrKind,
//     address : String,
// }

fn main() {
    let four = IpAddrKind::V4(String::from("127.0.0.1"));
    let six = IpAddrKind::V6(String::from("::1"));
    println!("{:?}",four);
    println!("{:?}",six);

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
}