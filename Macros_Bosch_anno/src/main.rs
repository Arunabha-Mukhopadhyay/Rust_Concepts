macro_rules! print_Name{
    ()=>{
        println!("Hello,arunabha");
    }
}
// declarative macros are defined using the macro_rules! macro and are invoked using the macro name followed by an exclamation mark and parentheses. They can take arguments, which are specified using the $ syntax. In this example, the print_domain macro takes a single argument, which is a string expression, and prints it to the console. 

macro_rules! print_domain{
    ($domain:expr)=>{
        println!("The domain is: {}", $domain);
    }
}

use std::fmt::{write, Debug,Formatter};
//use std::fmt;
#[derive(Debug, Clone)]

// struct User{
//     name: String,
//     age: u32,
//     email: String,
//     phone: String,
//     password: String,
// }

struct Info{
    is_male:bool,
    age:u32,
    name: String,
}

// impl std::fmt::Display for User {
//     fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result{
//         write!(f, "User {{ name: {}, age: {}, email: {}, phone: {}, password: {} }}", self.name, self.age, self.email, self.phone, self.password)
//     }
// }

fn main() {
    // let user = User{
    //     name: String::from("Arunabha"),
    //     age: 25,
    //     email: String::from("arunabha@gmail.com"),
    //     phone: String::from("9876543210"),
    //     password: String::from("Arunabha123"),
    // };

    //print!("{:?}", user);   
    // the {:?} syntax is used to print the debug representation of the user struct, which includes the field names and values. The #[derive(Debug)] attribute is used to automatically generate the implementation of the Debug trait for the User struct, which allows it to be printed using the {:?} syntax.

    //print!("{}", user);     
    // the {} syntax is used to print the value of the user struct, which includes the field values. The {:?} syntax is used to print the debug representation of the user struct, which includes the field names and values.


    //print_Name!();
    //print_domain!("web3.solana.com");
    //println!("Hello, world!");     is a declarative macro     


    //let user1 = String::from("arunabha");     
    // user1 is a String value with the value "arunabha" so if i use in user2 then the ownership of the value will pe moved to user2.
    // string does not implement copy trait . so it will not be copied to user2.
    let user1 = 2;      
    let user2 = user1;      
    // user2 is a copy of user1, and both variables can be used independently without affecting each other. This is because the i32 type implements the Copy trait, which allows for bitwise copying of values. When user1 is assigned to user2, a new copy of the value is created in memory, and both variables can be used without any issues.
    println!("user1 is {}, user2 is {}", user1, user2);


    let u1 = Info{
        is_male:true,
        age:25,
        name: String::from("Arunabha"),
    };
    let u2 = u1.clone();
    println!("u1 is {:?}, u2 is {:?}", u1, u2);

}



// difference between the copy/clone trait and referenceing and borrowing in rust is that the copy/clone trait creates a new instance of the value, while referencing and borrowing allows multiple variables to access the same value without creating a new instance.