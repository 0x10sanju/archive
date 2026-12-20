use std::time::Duration;

#[tokio::main]
async fn main() {
    // tokio::spawn()
    
    // for i in u8::MIN..u8::MAX {
    //    tokio::spawn(func1(i));
    // }
    // tokio::time::sleep(Duration::from_secs_f32(1.1)).await;
    // println!("Done");
        
    // tokio::join!()
    // tokio::join!(func1(1), func1(2), func1(3), func1(4), func1(5));

    // tokio::select! () / {} // preferred
    // Method 1
    println!("Method 1");
    tokio::select! {
        winner = func1(1) => {
            println!("Caller 1 won");
            println!("Got this from the winner: {winner}");
        },
        winner = func1(2) => {
            println!("Caller 2 won");
            println!("Got this from the winner: {winner}")
        }
    }

    // Method 2
    println!("Method 2");
    let winner = tokio::select! {
        winner = func1(1) => {
            winner
        },
        winner = func1(2) => {
            winner
        }
    };

    println!("Winner of method 2: {winner}");
}

async fn func1(n: u8) -> u8 {
    println!("Printed from func1() by {n}");
    tokio::time::sleep(Duration::from_secs(1)).await;
    println!("{n} finished");
    n
}

