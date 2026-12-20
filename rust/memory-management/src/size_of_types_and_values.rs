fn main() {
    println!("Size of char: {}", size_of::<char>());
    println!("Size of a val (10): {}", size_of_val(&10));
    println!("Size of a val (10u8: {}", size_of_val(&10u8));
    println!("Size of usize: {}", size_of::<usize>());
    println!("Size of isize: {}", size_of::<isize>());
}
