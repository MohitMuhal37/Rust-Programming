fn main() {
    // variable delare and mutations
    let mut x = 5;
    println!("The value of x is = {} ",x);
    x = 56;
    println!("The value of x is = {} ",x); 
    
    // creating a constant variable
    const MAX_NUM: u32 = 10000;
    println!("The value of is = {} ",MAX_NUM);

    // shadowing the variables
    let y = 45;
    println!("The value of y is = {} ",y);
    let y = y + y;
    println!("The value of y is = {} ",y);
    let y = y * 7;
    println!("The value of y is = {} ",y);

    let space = "     ";
    let space = space.len();
    println!("The value of space is = {} ",space);
}
