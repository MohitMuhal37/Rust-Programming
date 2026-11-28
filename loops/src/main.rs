fn main() {
    // infinite Loop
    // loop {
    //     println!("Hello Mohit");
    // }

    // While loop
    let mut number = 3;
    while number != 0 {
        println!("Hello I am Mohit {} ",number);
        number -= 1;
    }

    // printing counting with loop;
    let last: i32 = 10;
    let mut first: i32 = 1;
    while first <= last {
        println!("Counting is = {} ",first);
        first += 1;
    }

    // printing table using loop
    let mut start: i32 = 2;
    let end: i32 = 10;
    println!("Printing the Table of 2 \n{}  ",start);
    while start <= end {
        println!(" {} ", start * 2);
        start += 1;
    }
}
