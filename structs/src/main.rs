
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
        account  : 15,
        active   : true,
      };
      user.active = false;
      println!("UserName is = {} ",user.username);
      println!("Email is = {} ",user.email);
      println!("Account is = {} ",user.account);
      println!("Account active = {} ",user.active);


      let user1 = User {
        username : String::from("Max"),
        email    : String::from("Rohitmuhal@11092001@gmail.com"),
        ..user
      };

      println!("UserName is = {} ",user1.username);
      println!("Account active is = {} ",user1.active);

      let user2 = build_user(String::from("mohitmuhal@15122003"), String::from("Max"),user.account);
       println!("UserName is = {} ",user2.username);
       println!("Account active is = {} ",user2.active);
       println!("Account = {} ",user2.account);
}

fn build_user(email: String, username: String,account:u64) -> User {
      User {
      email: email,
      username: username,
      active: true,
      account,
 }
}