fn main() {
    let mut count = 0;
    loop {
        count += 1;
        if count == 3 {
            continue;
        }
        if count > 5 {
            break;
        }
        println!("loop count = {}", count);
    }

    let mut n = 0;
    let found = loop {
        n += 7;
        if n % 5 == 0 {
            break n;
        }
    };
    println!("first multiple of 7 and 5 = {}", found);

    let mut w = 3;
    while w > 0 {
        println!("while w = {}", w);
        w -= 1;
    }

    for i in 1..4 {
        println!("for exclusive i = {}", i);
    }

    for i in 1..=4 {
        println!("for inclusive i = {}", i);
    }

    for i in (1..=5).rev() {
        println!("reverse i = {}", i);
    }

    for i in (0..20).step_by(5) {
        println!("step_by i = {}", i);
    }

    'outer: for i in 1..=3 {
        for j in 1..=3 {
            if i * j == 4 {
                println!("breaking outer at i = {}, j = {}", i, j);
                break 'outer;
            }
            println!("i = {}, j = {}", i, j);
        }
    }

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("popped {}", top);
    }

    for i in 1..=5 {
        let label = match (i % 3, i % 5) {
            (0, 0) => "FizzBuzz".to_string(),
            (0, _) => "Fizz".to_string(),
            (_, 0) => "Buzz".to_string(),
            _ => i.to_string(),
        };
        println!("{}", label);
    }
}
