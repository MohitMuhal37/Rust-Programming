enum IpAddrKind {
    V4,
    V6,
}

struct IpAddr {
    kind : IpAddrKind,
    address : String,
}

fn main() {
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;

    let home = IpAddr {
        kind : IpAddrKind::V4,
        address : String::from("I am Ip adress 4"),
    };
    println!();
    println!("Type of adress is {} ",home.address);
    println!();
    let loop_back = IpAddr {
        kind : IpAddrKind::V6,
        address : String::from("I am Ip adress ::1"),
    };
    println!("Type of adress is {} ",loop_back.address);
    routes(four);
    routes(six);
}

fn routes(ip:IpAddrKind){
}