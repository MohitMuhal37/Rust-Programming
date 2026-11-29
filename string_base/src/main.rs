fn main() {
    let mut str = String::from("Hello");
    str.push_str(", Mohit");
    println!("{} ",str);

    let x = {
        let str1 = String::from("I am a coder");
        let str2 = str1;
        // println!("The value of str is = {} ",str1);
        println!("The value of str is = {} ",str2);
        str2
    };
    println!("The value of x is = {}",x);
        // println!("The value of str is = {} ",str1);
        // println!("The value of str is = {} ",str2);
}
