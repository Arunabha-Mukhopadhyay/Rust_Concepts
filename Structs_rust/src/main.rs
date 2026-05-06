// #[derive(Debug)]
// struct Rect{
//     width: u32,
//     height: u32,
// }

// impl Rect{
//     fn area(&self) -> u32{
//        return self.width * self.height;
//     }

//     fn perimeter(&self) -> u32{
//         return 2*(self.width + self.height);
//     }

//     fn print_something(a:u32) {
//         println!("static function: {}", a);
//     }
// }

// fn main() {
//     let rec1 = Rect{width: 30, height: 50};
//     println!("rec1 is {:?}",rec1);
//     println!("Area of rec1 is {}", rec1.area());
//     println!("Perimeter of rec1 is {}", rec1.perimeter());
//     Rect::print_something(42);
// }



use std::fs;
use std::f64::consts::PI;

// Enums:
enum Direction{
    North,
    South,
    East,
    West,   
}

enum Result{
    Ok(String),
    Err(String),
}

enum Shape{
    Circle(f64), // radius
    Rectangle(f64, f64), // width, height
    Square(f64), // side length
}

fn main(){
    let direction = Direction::North;
    let shape = Shape::Circle(5.0);
    let shape2 = Shape::Rectangle(4.0, 6.0);
    let shape3 = Shape::Square(3.0);

    let contents = fs::read_to_string("data.txt");
    match contents {
        Ok(contents) => println!("File contents: {}", contents),
        Err(e) => println!("Error reading file: {}", e),
    }


    // inout for the option enums:
    let ans = get_first_a(String::from("rAunabha"));
    match ans {
        Some(pos) => println!("First 'a' found at position: {}", pos),
        None => println!("No 'a' found in the string"),
    }


    calculate_area(shape);
    calculate_area(shape2);
    calculate_area(shape3);
    steer(direction);
}


fn get_first_a(s: String) -> Option<u32> {
    let mut count = 0;
    for c in s.chars(){
        count += 1;
        if c == 'a' || c == 'A'{
            return Some(count);
        }
    }
    None
}

fn calculate_area(shape: Shape) {
    match shape {
        Shape::Circle(radius) => println!("Area of Circle: {}", PI* radius * radius),
        Shape::Rectangle(width, height) => println!("Area of Rectangle: {}", width * height),
        Shape::Square(side) => println!("Area of Square: {}", side * side),
        _ => println!("Invalid shape"),
    } 
}


fn steer(direction: Direction){
    match direction {
        Direction::North => println!("Go North"),
        Direction::South => println!("Go South"),
        Direction::East => println!("Go East"),
        Direction::West => println!("Go West"),
        _ => println!("Invalid direction"),
    }
}