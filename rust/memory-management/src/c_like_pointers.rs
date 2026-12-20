fn main() {
    let mut n1 = 10;
    let mut n2 = 20;

    println!("Before: n1 is {n1} and n2 is {n2}");

    swap(&mut n1, &mut n2);
    println!("After:  n1 is {n1} and n2 is {n2}");
}

fn swap(n1: *mut i32, n2: *mut i32) {
    unsafe {
        let tmp: i32 = *n1;
        *n1 = *n2;
        *n2 = tmp;
    }
}
