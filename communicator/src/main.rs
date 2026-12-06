extern crate communicator;

pub mod a {
    pub mod series {
        pub mod of {
            pub fn nested() {
                println!("Hi i am series of nested Modules");
            }
        }
    }
}
fn main() {
    communicator::network::server::connect();
    communicator::client::connect();
    a::series::of::nested();
    let bc = communicator::multiply::mul(20, 4);
    println!("{}",bc);
}