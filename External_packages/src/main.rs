// LEARNING RUST WITH EXTERNAL PACKAGES/CRATES:

// use chrono::prelude::*;

// fn main() {
//     println!("Hello, world!");
//     let utc: DateTime<Utc> = Utc::now(); 
//     let locally = Local::now();
//     println!("The current time in local timezone is {}", locally);
//     println!("The current time in UTC is {}", utc);
// }







// LEARNING RUST WITH GENERICS AND TRAITS:
// use std::ops::Add;

// struct User{
//     username: String,
// }

// fn main() {
//     let result = add(5,10);         // cannot add the two integers without the add function, which is defined below
//     println!("The result of adding 5 and 10 is: {}", result);

//     let u1 = User{username: String::from("Arunabha")};
//     let u2 = User{username: String::from("John")};


//     let a = String::from("Arunabha");
//     let b = String::from("is learning");
//     display_elements(a,b);
//     //display_elements(u1,u2);  
//     // cannot display the elements of the User struct by accessing the username field, which is a String and implements the Display trait

//     display_elements(u1.username,u2.username);  
//     // can display the elements of the User struct by accessing the username field, which is a String and implements the Display trait
// }

// fn add<T: Add<Output = T>>(a: T, b: T) -> T {   // T is a generic type parameter that can be any type that implements the Add trait 
//     return a + b;
// }

// fn display_elements<T: std::fmt::Display> (a:T, b:T){
//     println!("The first element is: {}", a);
//     println!("The second element is: {}", b);
// }





// LEARNING RUST WITH THE GENERICS OVER STRUCTS:
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]

struct Rect<T>{
    width: T,
    height:T,
}
    
impl<T : std::ops::Add<Output=T> + Copy + std::ops::Mul<Output = T>> Rect<T>{
    fn area(&self) -> T{
       return self.width * self.height;
    }

    // fn perimeter(&self) -> T{
    //     return 2.0 * (self.width + self.height);
    // }
}

fn main() {
    let rec1 = Rect{width: 30, height: 50};
    let rec2 = Rect{width: 20.0, height: 40.0};

    println!("The area of the rectangle is: {}", rec1.area());
    //println!("The perimeter of the rectangle is: {}", rec1.perimeter());

    println!("The area of the rectangle is: {}", rec2.area());
    // println!("The perimeter of the rectangle is: {}", rec2.perimeter());
}