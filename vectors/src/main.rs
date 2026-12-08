use std::vec;

fn main() {
   let vector = vec![1,2,3,4,5,6,7];
   println!("{}",vector[0]);
   println!();

//    loop threw on a vector
    // for i in vector{
    //     println!("{}",i);
    // }

    let third: &i32 = &vector[2];
    println!("{}",third);

    let third: Option<&i32> = vector.get(50);
    println!("{:?}",third);

    match vector.get(3) {
        Some(val) => println!("Found value is = {}",val),
        None => println!("Found Nothing"),
    }

    for i in &vector {
        // println!("{}",i);
    }

    // mutable
    let mut v = vec![10,34,655];
    for i in &mut  v{
        *i+=10;
        print!("{}, ",i);
    }
}
