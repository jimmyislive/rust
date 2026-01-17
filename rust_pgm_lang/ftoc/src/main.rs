use std::io;

fn main() {
    println!("Enter temperature in Farenheight");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let faren: f64 = input
        .trim()
        .parse()
        .expect("Not a valid float");

    println!("You entered {faren}");

    let centi = (5 as f64/9 as f64)*(faren - 32.0);

    println!("Centigrade temperature is: {centi:.2}");


}
