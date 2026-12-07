#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    fn turn_right(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }
}

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
    Triangle(f64, f64, f64),
    Point,
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
            Shape::Point => 0.0,
        }
    }
}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    Color(u8, u8, u8),
}

#[derive(Debug)]
enum Level {
    Low = 1,
    Medium = 5,
    High = 10,
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("division by zero"))
    } else {
        Ok(a / b)
    }
}

fn find_first_even(v: &[i32]) -> Option<i32> {
    v.iter().copied().find(|x| x % 2 == 0)
}

fn handle(msg: Message) {
    match msg {
        Message::Quit => println!("quit"),
        Message::Move { x, y } => println!("move to {}, {}", x, y),
        Message::Write(text) => println!("write {}", text),
        Message::Color(r, g, b) => println!("color {} {} {}", r, g, b),
    }
}

fn main() {
    let mut d = Direction::North;
    for _ in 0..5 {
        println!("{:?}", d);
        d = d.turn_right();
    }
    println!("is north: {}", d == Direction::North);

    let shapes = vec![
        Shape::Circle(2.0),
        Shape::Rectangle { width: 3.0, height: 4.0 },
        Shape::Triangle(3.0, 4.0, 5.0),
        Shape::Point,
    ];
    for s in &shapes {
        println!("{:?} area = {:.2}", s, s.area());
    }

    handle(Message::Quit);
    handle(Message::Move { x: 10, y: -3 });
    handle(Message::Write(String::from("hello")));
    handle(Message::Color(255, 128, 0));

    println!("Low = {}, Medium = {}, High = {}", Level::Low as i32, Level::Medium as i32, Level::High as i32);
    println!("{:?}", Level::High);

    match divide(10.0, 2.0) {
        Ok(v) => println!("ok {}", v),
        Err(e) => println!("err {}", e),
    }
    match divide(1.0, 0.0) {
        Ok(v) => println!("ok {}", v),
        Err(e) => println!("err {}", e),
    }

    let list = [1, 3, 6, 7];
    if let Some(n) = find_first_even(&list) {
        println!("first even = {}", n);
    }
    println!("none case = {:?}", find_first_even(&[1, 3, 5]));

    let maybe: Option<i32> = Some(5);
    println!("unwrap_or = {}", maybe.unwrap_or(0));
    println!("map = {:?}", maybe.map(|x| x * 2));
}
