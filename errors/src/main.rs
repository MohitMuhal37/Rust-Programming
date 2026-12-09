use std::fs::File;
fn main() {
    let f = File::open("max.txt");
    let f = match f {
        Ok(file) => file,
        Err(error) => {
            panic!("File not Exist :?{} ",error);
        }
    };
}
