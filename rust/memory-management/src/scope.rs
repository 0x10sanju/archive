fn main() {
    let mut s1 = String::from("Created by S1");

    {
        let s2 = &mut s1;
        *s2 = String::from("Updated by S2");

        println!("{s2}");
    }

    println!("{s1}");
}
