fn main() {
  let mut x = 5;
  println!("The val of x is {x}");
  
  x = 6;
  println!("The NEW val of x is {x}");

  // shadowing
  let y = 10;
  let y = 11;

  println!("The val of y is {y}");

  const MY_CONST_VAL: u32 = 50;
}

