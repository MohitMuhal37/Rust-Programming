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

    let arr = [10,2,3,4,5];
    let mut index = 0;
    while index < 5 {
        println!("Value is = {} ",arr[index]);
        index += 1;
    }
    println!();
    for element in arr.iter() {
         println!("Value is = {} ",element);
    }
    println!();
     for element in arr.rev() {
         println!("Value is = {} ",element);
    }
}
