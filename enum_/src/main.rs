fn main() {
    println!("Hello, world!");



enum ipAdressKind {
    V4,
    V6,
}
route(ipAdressKind::V4());
route(ipAdressKind::V6());
}

enum ipAdress {
    V4(String),
    V6(String),
}

Let home = ipAdress::V4(String::from("127.0.0.1"));
Let loopback = ipAdress::V6(String::from("::1"));

//Advanced enum

enum Ippadress {
    V4(u8, u8, u8, u8),
    V6(String),
}