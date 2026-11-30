use std::io;  //explanations.md line1 and 4
fn main(){
    println!("hi");
    gueess();
}
fn gueess(){
 println!("number ");
println!("inp. your number");
let mut guess = String::new();//creates a empty 'string'

io::stdin()
    .read_line(&mut guess)
    .expect("fai;ed to read ");
println!("you guessed : {guess}");
}