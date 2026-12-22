// Global Variables

// static, const

// Cannot be changed once declared
const NAME: &str = "Sanju Sabu";

// Can be changed
static AGE: u32 = 19;

fn main(){
    info();
}

fn info(){
    // Local variable
    let date: &str = "December 9th 2025";

    println!("My name is {}\nI'am {} years old\nToday is {}", NAME, AGE, date);
}

