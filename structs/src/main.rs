struct User {
    name : String,
    email : String,
    account : u32,
    active : bool,
}

fn main() {
	let user = User {
	name :String::from("Mohit"),
	email :String::from("Mohit@gmail.com"),
	account : 1,
	active : true,
	};
	println!();
	println!("1st User Data");
	println!("Username = {} ",user.name);
	println!("Email = {} ",user.email);
	println!("Account = {} ",user.account);
	println!("Active = {} ",user.active);
	
	println!();	
	println!("2nd User Data");
	let user2 = new_struct(String::from("Max"),String::from("Max@gamil.com"));
	println!("Username = {} ",user2.name);
	println!("Email = {} ",user2.email);
	println!("Account = {} ",user2.account);
	println!("Active = {} ",user2.active);
	println!();
	
	let user3 = User {
	name : String::from("Jhon."),
	email : String::from("JhonWick@Assasin.com"),
	account : user.account,
	..user //for all Users data
	};	
	println!("3rd User Data");
	println!("Username = {} ",user3.name);
	println!("Email = {} ",user3.email);
	println!("Account = {} ",user3.account);
	println!("Active = {} ",user3.active);
}
	

fn new_struct(name:String, email:String) -> User {
	
	User {
	name,
	email,
	account:1,
	active:false,
	}

}