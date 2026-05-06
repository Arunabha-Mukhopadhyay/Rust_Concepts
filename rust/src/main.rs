// fn main() {
//     // println!("Hello, world!");   // invoking macro 
//     // let a = sum(1,2);
//     // println!("sum is {}",a);
//     let a = vec![1,2,3,4];
//     println!("vec is {:?}",a);

//     let name = String::from("Arunabha");
//     println!("name is {}",name);
// }



fn main(){
  let s = String::from("hello");
  takes_ownership(s);   // s is moved to the function, and is no longer valid here

  //println!("s is: {}", s);  // this will cause a compile-time error because s ownership has been moved  

  let x = 5;
  moves_copy(x);  // x is copied to the function, and is still valid here

  println!("x is: {}", x);  // this will work because x is still valid here

}

fn takes_ownership(some_string: String) {     // s ownership is now the some_string variable in this function
  println!("The variable `some_string` is: {}", some_string); 
}     // scope of some_string ends here, and the memory is freed

fn moves_copy(some_integer: i32) {
  println!("The variable `some_integer` is: {}", some_integer);
}  // scope of some_integer ends here, and the memory is freed