// Compound data type in Rust
// int, float, bool, char


// (1)
// int (Integer)
// Signed (Positive and negative numbers)
// i8, i16, i32, i64, i128

// Unsigned (Positive numbers only) 
// u8, u16, u32, u64, u128

fn addition_of_int(){
    let x: u32 = 20;
    let y: u32 = 10;
    println!("{} + {} = {}", x, y, x+y);
}


// (2)
// float
// f32, f64

fn addition_of_float(){
    let x: f32 = 19.5;
    let y: f32 = 10.5;
    println!("{} + {} = {}", x, y, x+y);
}

fn main(){
    addition_of_int();
    addition_of_float();
    is_earth_flat();
    is_python_easy();
    first_letter_in_alphabet();
}


// (3)
// bool (Boolean)
// true, false

fn is_earth_flat(){
    let is_flat: bool = false;
    println!("Is Earth flat? {}", is_flat); 
}

fn is_python_easy(){
    let is_easy: bool = true;
    println!("Is Python easy? {}", is_easy);
}


// (4)
// char (character)

fn first_letter_in_alphabet(){
    let letter: char = 'A';
    println!("{} is the first character in alphabet", letter)
}
