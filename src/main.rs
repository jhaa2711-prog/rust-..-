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
    .read_line(&mut guess)//takes the input 
    .expect("failed to read ");
//trials and errors 
/* meaning 
if it fails ... it fails :D 
it happens when its a err not ok , expect*/
println!("you guessed : {guess}");
}
