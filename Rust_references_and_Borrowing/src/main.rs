// Borrowing

fn main(){
    let mut s1 = String::from("Arunabvha");
    let len = cal_len(&s1);

    //mutable reference:
    let  s2 = &mut s1;
    s2.push_str(" is learning");
    let len2 = cal_len(s2);

    // println!("s2 is {:?}", s2);
    // println!("The length of s2 is: {}", len2);           
    
    // this will not cause a compile time error as the mutable scope of s2 ends here and the memory is freed

    // immutable reference:
    // let s3 = &s1;
    // let len3 = cal_len(s3);

    // println!("s1 is {:?}", s1);
    println!("The length of the string is: {}", len);
    //println!("The length of s3 is: {}", len3);
    println!("s2 is {:?}", s2);
    println!("The length of s2 is: {}", len2);
    

}

fn cal_len(s: &String) -> usize {   // s is a reference to a String, and does not take ownership of the String
    s.len()  // we can use the reference to access the String's data, but we cannot modify it
}  // scope of s ends here, but since s does not have ownership of the String, nothing happens