# [derive(Debug)]
struct Rectangle {
    width : u32,
    height : u32,
}
fn main() {
    let height:i32 = 10;
    let width:i32 = 30;

    // calling and printing functions and its values
    println!("The area of rectangle is = {} ",rectangles(height, width));
    // using tuples to create this length function
    let rect:(i32,i32) = (30,20);
     println!("The area of rectangle is = {} ",rect_tup(rect));

     let rectangl = Rectangle {
        width : 40,
        height : 50,
     };
    
     println!("The area of rectangle is = {} ",rcts(&rectangl));
     println!("The area of rectangle is = {:#?} ",rectangl);

}

fn rcts(rct: &Rectangle) -> u32 {
    rct.height * rct.width
}

fn rect_tup(h:(i32,i32)) -> i32 {
    h.0 * h.1
}

// basic syntax of creating function
fn rectangles(h:i32,w:i32) -> i32 {
    h*w
}