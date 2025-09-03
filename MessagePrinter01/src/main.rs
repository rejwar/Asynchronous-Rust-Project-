use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(10);

    // Task A
    let tx1 = tx.clone();
    tokio::spawn(async move {
        for i in 1..=3 {
            tx1.send(format!("Message {i} from A")).await.unwrap();
            sleep(Duration::from_millis(500)).await;
        }
    });

    // Task B
    tokio::spawn(async move {
        for i in 1..=3 {
            tx.send(format!("Message {i} from B")).await.unwrap();
            sleep(Duration::from_millis(700)).await;
        }
    });

    // Consumer
    while let Some(msg) = rx.recv().await {
        println!("Got: {msg}");
    }
}
