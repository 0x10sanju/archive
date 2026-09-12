fn main() {
    let pi: f64 = 3.14;

    let pi_to_bits: u64 = pi.to_bits();

    println!("Bits of pi {pi}: {pi_to_bits}");
}
