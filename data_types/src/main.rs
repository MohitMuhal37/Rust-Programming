fn main() {
    // Signed Integers in Rust
    let a = 45;
    println!("The value of a is = {} ",a);
    let b: i8 = 123;
    let c: i16 = -3467; 
    let d: i32 = -367; 
    let e: i64 = 60977; 
    println!("The value of b is = {} " ,b);
    println!("The value of c is = {} " ,c);
    println!("The value of d is = {} " ,d);
    println!("The value of e is = {} " ,e);
    println!();
    // unsigned Integer in rust
    let f: u8 = 23;
    let g: u16 = 564;
    let h: u32 = 234564;
    let i: u64 = 456434564;
    println!("The value of f is = {} ",f);
    println!("The value of g is = {} ",g);
    println!("The value of h is = {} ",h);
    println!("The value of i is = {} ",i);

    // writing integer literal in any form
    let _j: i32 = 98__222;
    let _j: i32 = 0xff;
    let _j: i32 = 0o76;
    let _j: u8 = b'A';
    let j: u8   = 109u8;
    println!("The value of j is = {} ",j);

    // floating points
    let k: f32 = 345.10679899;
    println!("The value of k is = {} ",k);

    // booleans 
    let t: bool = true;
    let fals: bool = false;
    println!("The value of t is = {} ",t);
    println!("The value of false is = {} ",fals);

    // character type
    let char: char = '\u{1F647}';
    println!("the value of char is = {}, ",char);

    let kl: i16 = -129;
    let lk: i8 = kl as i8;
    println!("the value of lk is = {} ",lk);

    tuples();
    arr();
    let fn_value: i32 = param_fn(10, 20);
    println!("The value of Function is = {} ",fn_value);
    block_scope();
}

fn tuples() {
    let x: (i32, f64, u16) = (-34532, 3.5, 546);
    let (_a,b,_c) = x;
    println!("the value of tuple is = {} ",b.floor()); 
    println!("the value of tuple is = {} ",b); 
}

fn arr() {
    let a: [i32; 6]  = [1,2,3,4,5,6];
    println!("{} ",a[4]); 
}

fn param_fn(x: i32, y: i32) -> i32 {
        x+y
}

fn block_scope() {
    let a: i32 = 98;
    let x: i32 = {
        let a: i32 = 5;
        a + 90
        // x = x+34
    };
    println!("The value of x is = {} ",x);
    println!("{} ", a);
}