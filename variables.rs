const MAX_POINTS: u32 = 100_000;

fn main() {
    let x = 10;
    let mut y = 20;
    y += 5;

    let x = x * 2;

    let age: u8 = 21;
    let big: i64 = -9_000_000_000;
    let pi: f64 = 3.14159;
    let is_ok: bool = true;
    let letter: char = 'R';

    let text: &str = "hello";
    let mut owned = String::from("Oggy");
    owned.push_str(" Rust");

    let tuple = (1, 2.5, 'z');
    let (a, b, c) = tuple;

    let arr = [1, 2, 3, 4, 5];
    let zeros = [0; 3];

    let mut v = Vec::new();
    v.push(10);
    v.push(20);
    v.push(30);

    println!("x = {}, y = {}", x, y);
    println!("age = {}, big = {}, pi = {}", age, big, pi);
    println!("is_ok = {}, letter = {}", is_ok, letter);
    println!("text = {}, owned = {}", text, owned);
    println!("tuple = {:?}, a = {}, b = {}, c = {}", tuple, a, b, c);
    println!("tuple.0 = {}", tuple.0);
    println!("arr = {:?}, first = {}, len = {}", arr, arr[0], arr.len());
    println!("zeros = {:?}", zeros);
    println!("vec = {:?}", v);
    println!("MAX_POINTS = {}", MAX_POINTS);

    let sum: i32 = arr.iter().sum();
    let casted = sum as f64 / 2.0;
    println!("sum = {}, casted = {}", sum, casted);
}
