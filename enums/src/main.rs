enum IpAddrKind {
    v4,
    v6,
}

fn main() {
    let four = IpAddrKind::v4;
    let six = IpAddrKind::v6;

    routes(four);
    routes(six);
}

fn routes(ip:IpAddrKind){
}