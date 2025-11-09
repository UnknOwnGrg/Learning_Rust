use std::cmp::Ordering; 
use std::io;
use rand::Rng;

fn main(){
    println!("Hello , World");

    //rng means Random Number Generator
    let secret_number: u32   = rand::thread_rng().gen_range(1..=100);

    loop{
         println!("Please input your guess."); 
    
    //A Variable that stores the numbers.
    //mut means mutable it can change any time or it has permission to change it's value.
    let mut guess = String::new();

    io::stdin()
    .read_line(&mut guess)
    .expect("Failed to read line");

    let guess: u32 = match guess.trim().parse() {
                Ok(num) => num,
                Err(_) => continue,
            };
    

    println!("You guessed : {guess}"); 


    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too Small...!!"),
        Ordering::Greater => println!("Tooo Big...!!!"),
        Ordering::Equal =>{
            println!("You win!!!!!");
            break;
        }         
    }
    }
}