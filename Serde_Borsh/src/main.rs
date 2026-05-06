//use serde::{Serialize, Deserialize};
use borsh::{BorshSerialize, BorshDeserialize};

//#[derive(Serialize, Deserialize, Debug,Clone)]
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
struct MyStruct {
    name: String,
    age: u32,
}

// fn main(){
//     let u = MyStruct{
//         name: String::from("arunabha"),
//         age: 25,
//     };

//     // Serialize the struct into a JSON string
//     let string = serde_json::to_string(&u);
//     println!("Serialized: {:?}", string);
//     match string{
//         Ok(ref s) => {
//             println!("Serialized: {}", s);
//         }
//         Err(ref e) => {
//             eprintln!("Error serializing: {}", e);
//         }
//     }

//     // Deserialize the JSON string back into a struct
//     let deserial: Result<MyStruct, serde_json::Error> = serde_json::from_str(&string.unwrap());
//     match deserial{
//         Ok(s) => {
//             println!("Deserialized: {:?}", s);
//         }
//         Err(e) => {
//             eprintln!("Error deserializing: {}", e);
//         }
//     }
// }


// fn main(){

//     let u = MyStruct{
//         name: String::from("arunabha"),
//         age: 25,
//     };

//     let mut v:Vec<u8> = Vec::new();

//     let ans = u.serialize(&mut v);

//     match ans{
//         Ok(_) => {
//             println!("Serialized: {:?}", v);
//         }
//         Err(e) => {
//             eprintln!("Error serializing: {}", e);
//         }
//     }
//     // println!("Serialized: {:?}", ans);
//     let user = MyStruct::try_from_slice(&v);
//     match user{
//         Ok(u) => {
//             println!("Deserialized: {:?}", u);
//         }
//         Err(e) => {
//             eprintln!("Error deserializing: {}", e);
//         }
//     }
// }



// Lifetime: it is a way to specify the scope of a reference. The lifetime of a reference is the scope in which it is valid.

fn main(){
    let s = String::from("Hello,world!");
    let ans;
    {
        let s2 = String::from("arunabha");
        ans = longest(&s, &s2);

        println!("Longest: {}", ans);
    }
}
fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() {
        s1
    } else {
        s2
    }   
}