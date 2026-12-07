use std::collections::HashMap;

fn main() {
    let nums = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    for n in nums.iter() {
        print!("{} ", n);
    }
    println!();

    let mut mutable = vec![1, 2, 3];
    for n in mutable.iter_mut() {
        *n *= 10;
    }
    println!("iter_mut = {:?}", mutable);

    let squares: Vec<i32> = nums.iter().map(|x| x * x).collect();
    println!("squares = {:?}", squares);

    let evens: Vec<&i32> = nums.iter().filter(|x| *x % 2 == 0).collect();
    println!("evens = {:?}", evens);

    let total: i32 = nums.iter().sum();
    let product: i64 = nums.iter().map(|&x| x as i64).product();
    println!("sum = {}, product = {}", total, product);

    let folded = nums.iter().fold(0, |acc, x| acc + x * 2);
    println!("fold = {}", folded);

    for (i, v) in nums.iter().enumerate().take(3) {
        println!("index {} value {}", i, v);
    }

    let names = ["a", "b", "c"];
    let ages = [10, 20, 30];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{} is {}", name, age);
    }

    println!("any > 9: {}", nums.iter().any(|&x| x > 9));
    println!("all > 0: {}", nums.iter().all(|&x| x > 0));
    println!("position of 5: {:?}", nums.iter().position(|&x| x == 5));
    println!("max = {:?}, min = {:?}", nums.iter().max(), nums.iter().min());

    let skipped: Vec<_> = nums.iter().skip(7).collect();
    println!("skip(7) = {:?}", skipped);

    let chained: Vec<i32> = (1..3).chain(8..10).collect();
    println!("chain = {:?}", chained);

    for c in "rust".chars() {
        print!("{}-", c);
    }
    println!();

    let mut scores: HashMap<&str, i32> = HashMap::new();
    scores.insert("alice", 90);
    scores.insert("bob", 75);
    let mut keys: Vec<_> = scores.keys().collect();
    keys.sort();
    for k in keys {
        println!("{} => {}", k, scores[k]);
    }

    let owned = vec![String::from("x"), String::from("y")];
    for s in owned.into_iter() {
        println!("consumed {}", s);
    }

    let words = vec!["apple", "banana", "cherry"];
    let lengths: Vec<usize> = words.iter().map(|w| w.len()).collect();
    println!("lengths = {:?}", lengths);

    let (small, large): (Vec<i32>, Vec<i32>) = nums.iter().partition(|&&x| x < 6);
    println!("small = {:?}, large = {:?}", small, large);

    let windows: Vec<i32> = nums.windows(2).map(|w| w[0] + w[1]).collect();
    println!("windows = {:?}", windows);

    let chunks: Vec<Vec<i32>> = nums.chunks(4).map(|c| c.to_vec()).collect();
    println!("chunks = {:?}", chunks);
}
