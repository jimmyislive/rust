
use std::io;

fn main() {
    println!("Enter N for the fibonacci series");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Could not read N");

    let num: u32 = input
        .trim()
        .parse()
        .expect("Not a valid number");

    let out = fib(num);

    println!("{out}");
}

fn fib(n: u32) -> u32 {
    if n == 0 || n == 1 {
        n
    } else {
        fib(n-1) + fib(n-2)
    }
}
