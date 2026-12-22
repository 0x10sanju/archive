// Compound data types
// array, tuples

// (1) 
// array

fn main(){
    println!("Number: {}", numbers());
}

fn numbers() -> u32 {
    let nums: [u32; 4] = [8,9,30,45];

    println!("Numbers: {:?}", nums);
    return nums[1];
}

