fn main() {
    let height:i32 = 10;
    let width:i32 = 30;

    // calling and printing functions and its values
    println!("The area of rectangle is = {} ",
            rectangles(height, width));
}

// basic syntax of creating function
fn rectangles(h:i32,w:i32) -> i32 {
    h*w
}