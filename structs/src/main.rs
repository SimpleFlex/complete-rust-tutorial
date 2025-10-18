fn main() {
   struct Book {
    title: String,
    author: String,
    pages: u32,
    available: bool,
   }

   struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
   }
   let mut User1 = User {
    active: true,
    username: String::from("primo"),
    email: String::from("smartmichael@.com"),
    sign_in_count: 1,
   }

   user.username = String::from("laxman");
   println!("username is : {}", user.username);

   fn build_user(email: String, username: String) -> User {
    User {
        email,
        username,
        active: true,
        sign_in_count: 1,
    }
   }

   // creating instance from other instance 
   let user2 = User {
    email: String::from("smartmichael@.com"),
    ...user1,
}

// Tuple Structs
struct Color(i32, i32, i32);
struct color(i32,i32,i32);

let black = Color(0,0,0);
let white = color(255,255,255);

//unit-like structs

struct AlwaysEqual;
let subject = AlwaysEqual;
}
