use std::time::Duration;

#[tokio::main]
async fn main() {
    for _ in u8::MIN..=u8::MAX {
        tokio::spawn(func1());
    }

    tokio::time::sleep(Duration::from_secs_f64(1.1)).await;
}

async fn func1() {
    tokio::time::sleep(Duration::from_secs(1)).await;
    println!("Printed from func1()");
}


