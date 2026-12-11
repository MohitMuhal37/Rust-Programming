use std::fs::File;
use std::io::ErrorKind;
fn main() {
   let v = vec![10,20,30];
//    println!("{}",v[1]);
   let file_open = File::open("max.txt");
//    println!("{:?}",file_open);

   match file_open {
     Ok(file) => file,
     Err(error) => match error.kind() {
         ErrorKind::NotFound => match File::create("mat.txt") {
             Ok(fc) => fc,
             Err(err)=> panic!("unable to create this file {err}"),
         },
         _ =>{
             panic!("there is an");
         }
     },
   };
}
