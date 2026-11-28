fn main() {
    let number: i32 = 7;
    if number <= 7{
        println!("Conditon is true");
    }else {
        println!("Condition is false");
    }

    let val: i32 = 3;
    if val != 0 {
        println!("Value is other than Zero");
    }

    // multiple if else 
    if number % 4 == 0 {
        println!("Number is divisible by 4 ");
    } else if number % 7 == 0 {
        println!("Number is divisible by 7 ");
    } else if number % 2 == 0 {
        println!("Number is divisible by 2 ");
    } else {
        println!("Number is not divisible by 4, 7, 2");
    }

    // using if in a let Statement
    let condition = true;
    let value = if condition {
        println!("condition is true");
    } else {
        println!("condition is false");
    };
}
