
//    creating a struct
      struct User {
        username : String,
        email    : String,
        account  : u64,
        active   : bool,
      }

fn main() {
      let mut user = User {
        username : String::from("Mohit"),
        email    : String::from("mohitmuhal@15122003@gmail.com"),
        account  : 1,
        active   : true,
      };
      user.active = false;
      println!("UserName is = {} ",user.username);
      println!("Email is = {} ",user.email);
      println!("Account is = {} ",user.account);
      println!("Account active = {} ",user.active);
}
