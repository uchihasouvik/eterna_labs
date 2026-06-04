# Eterna Labs - 5v5 Real-Time Competitive Matchmaker

## Overview

For this assignment, I built a matchmaking service in Rust that groups players into balanced 5v5 matches while keeping matchmaking latency low.

The system keeps all players in memory, continuously scans for matchmaking opportunities, and creates balanced teams based on player ratings. I also added a simple dashboard, metrics endpoint, and a load testing script to simulate thousands of concurrent players.

The project was built using Tokio, Axum, and DashMap.

---

## Design Approach

The biggest challenge in matchmaking is balancing two competing goals:

1. Create matches quickly.
2. Create fair matches.

If matchmaking is too strict, players wait forever.

If matchmaking is too loose, players get poor-quality matches.

My solution was to start with strict rating requirements and gradually relax them as players wait longer in the queue.

---

## State Management

Since the player pool is accessed frequently by both API requests and matchmaking workers, I wanted something more scalable than a single Mutex.

I used DashMap for:

* Waiting players
* Rating buckets
* Match storage

This allows concurrent access to different parts of the state while keeping the implementation relatively simple.

Shared state is wrapped inside an `Arc<AppState>` so it can be safely used across asynchronous tasks.

---

## Matchmaking Strategy

Instead of scanning every player in the queue, players are grouped into rating buckets.

```text
bucket = rating / 100
```

When matching players, the engine only searches nearby buckets.

This reduces the search space significantly while still finding players with similar skill levels.

After collecting candidates, they are sorted by rating and a sliding-window search is used to find the group of 10 players with the smallest rating spread.

In practice this produced much tighter matches than simply taking the first 10 available players.

---

## Constraint Relaxation

One issue with skill-based matchmaking is that highly skilled or very low-skilled players can get stuck waiting.

To handle this, the allowed rating range expands over time.

| Wait Time | Allowed Spread |
| --------- | -------------- |
| 0-10 sec  | ±50            |
| 11-20 sec | ±100           |
| 21-30 sec | ±200           |
| 30+ sec   | ±400           |

This helps avoid starvation while still prioritizing match quality.

---

## Team Balancing

Finding 10 compatible players is only part of the problem.

The selected players still need to be divided into fair teams.

For this implementation I sort players by rating and distribute them between Team A and Team B using a simple balancing strategy.

The goal is to keep average team ratings as close as possible without introducing expensive optimization logic.

Looking at the generated matches, team ratings remain very close in most cases.

---

## Metrics

I added a metrics endpoint to track:

* Number of waiting players
* Total matches created
* Average wait time

Metrics are maintained using atomic counters so they can be updated without introducing locks into the hot path.

---

## Load Testing

To test the system under load, I created a separate load testing binary.

The script submits 10,000 concurrent player requests using Reqwest and Tokio tasks.

During testing the engine successfully created:

* 996 matches
* 9,960 matched players
* 40 remaining queued players

while maintaining low queue times.

This gave me confidence that the matchmaking logic and shared state implementation were working correctly.

---

## Complexity

### Queue Insertion

Adding a player to the queue:

```text
O(1)
```

### Bucket Insertion

```text
O(1)
```

### Matchmaking

Let `n` be the number of candidate players collected from nearby buckets.

Sorting:

```text
O(n log n)
```

Sliding-window search:

```text
O(n)
```

Overall matchmaking complexity:

```text
O(n log n)
```

### Memory Usage

```text
O(P)
```

where `P` is the number of waiting players.

---

## Running the Project

### Clone the Repository

```bash
git clone <repository-url>
cd eterna_labs
```

### Verify the Build

```bash
cargo check
```

### Build the Project

```bash
cargo build
```

### Start the Matchmaking Server

```bash
cargo run --release --bin eterna_labs
```

The dashboard will be available at:

```text
http://localhost:3000
```

### Run the Load Test

Open a second terminal and execute:

```bash
cargo run --release --bin load_test
```

---

## API Endpoints

| Method | Endpoint           | Description         |
| ------ | ------------------ | ------------------- |
| GET    | `/health`          | Health check        |
| POST   | `/queue/join`      | Add player to queue |
| GET    | `/metrics`         | View metrics        |
| GET    | `/matches`         | Match summaries     |
| GET    | `/matches/details` | Match details       |

---

## Dashboard

The project includes a lightweight dashboard available at:

```text
http://localhost:3000
```

The dashboard displays:

* Live matchmaking metrics
* Match history
* Team compositions
* Match quality information

---

## Screenshots

### Dashboard

![Dashboard](screenshots/dashboard.png)


### Load Test

![Load Test](screenshots/load_test.png)

---


## Tech Stack

* Rust
* Tokio
* Axum
* DashMap
* Serde
* UUID
* Reqwest
* Chrono
* Tracing

---

## Closing Notes

The goal of this project was not only to create matches, but also to think about the trade-offs that real matchmaking systems face: latency, fairness, concurrency, and scalability.

