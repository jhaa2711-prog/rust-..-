use std::io;  
fn main(){
    println!("hi");
    gueess();
}
fn gueess(){
 println!("number ");
println!("inp. your number");
let mut guess = String::new();

io::stdin()
    .read_line(&mut guess)
    .expect("fai;ed to read ");
println!("you guessed : {guess}");
}