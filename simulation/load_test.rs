use futures::future::join_all;
use reqwest::Client;
use serde_json::json;
use std::time::Instant;

#[tokio::main]
async fn main() {

    let client = Client::new();

    let total_players = 10_000;

    println!("Starting load test...");
    println!("Players: {}", total_players);

    let start = Instant::now();

    let mut tasks = Vec::new();

    for player_id in 1..=total_players {

        let client = client.clone();

        let rating =
            500 + ((player_id * 37) % 2500) as i32;

        let task = tokio::spawn(async move {

            let body = json!({
                "player_id": player_id,
                "rating": rating
            });

            let _ = client
                .post(
                    "http://localhost:3000/queue/join"
                )
                .json(&body)
                .send()
                .await;
        });

        tasks.push(task);
    }

    join_all(tasks).await;

    let duration = start.elapsed();

    let throughput =
        total_players as f64
        / duration.as_secs_f64();

    println!();
    println!("Load Test Completed");
    println!("====================");
    println!(
        "Players Submitted : {}",
        total_players
    );

    println!(
        "Duration : {:.2?}",
        duration
    );

    println!(
        "Throughput : {:.2} players/sec",
        throughput
    );
}