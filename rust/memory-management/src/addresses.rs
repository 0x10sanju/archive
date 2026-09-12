fn main() {
    let n1 = 10;
    let n2 = &n1;

    println!("n1: {n1}");
    println!("n2: {n2}");
    println!("Address of n1: {:p}", &n1);
    println!("Address of n2: {:p}", &n2);
    println!("Address of what n2 points to (METHOD #1): {:p}", n2);
    println!("Address of what n2 points to (METHOD #2): {:p}", &*n2);
}
