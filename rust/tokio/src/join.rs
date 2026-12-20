#![allow(unused)]

#[tokio::main]
async fn main() {
    let a = async1().await;
    let b = async2().await;

    println!("a: {a}");
    println!("b: {b}");

    let (c, d) = tokio::join!(async1(), async2());

    println!("c: {c}");
    println!("d: {d}");
}

async fn async1() -> i32 {
    println!("Print by async1()");
    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    println!("Print after sleep by async1");
    1
}

async fn async2() -> i32 {
    println!("Print by async2()");
    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    println!("Print after sleep by async2");
    2
}
