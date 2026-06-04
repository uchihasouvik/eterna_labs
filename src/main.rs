mod api;
mod matchmaking;
mod models;
mod state;
mod workers;

use std::sync::Arc;

use axum::{
    Router,
    response::Html,
    routing::{get, post},
};

use state::app_state::AppState;

/*
 * Root Route
 * GET /
 */
async fn home() -> Html<&'static str> {
    Html(
        r#"
<!DOCTYPE html>
<html>
<head>
    <title>Rust Matchmaker Dashboard</title>

    <style>

        body {
            font-family: Arial;
            padding: 20px;
        }

        table {
            border-collapse: collapse;
            width: 100%;
        }

        th, td {
            border: 1px solid black;
            padding: 8px;
        }

    </style>

</head>

<body>

<h1>🚀 Matches Dashboard</h1>

<button onclick="loadMetrics()">
    Refresh Metrics
</button>

<button onclick="loadMatches()">
    Refresh Matches
</button>

<h2>Metrics</h2>

<pre id="metrics"></pre>

<h2>Match Details</h2>

<div id="matches"></div>

<script>

async function loadMetrics() {

    const res =
        await fetch('/metrics');

    const data =
        await res.json();

    document
        .getElementById('metrics')
        .innerText =
        JSON.stringify(data, null, 2);
}

async function loadMatches() {

    const res =
        await fetch(
            '/matches/details'
        );

    const data =
        await res.json();

    let html =
        '<table>';

    html += `
    <tr>
        <th>Match ID</th>
        <th>Average Rating</th>
        <th>Team A</th>
        <th>Team B</th>
    </tr>
    `;

    data.forEach(match => {

        html += `
        <tr>
            <td>${match.match_id}</td>
            <td>${match.average_rating}</td>
            <td>${match.team_a_ratings}</td>
            <td>${match.team_b_ratings}</td>
        </tr>
        `;
    });

    html += '</table>';

    document
        .getElementById('matches')
        .innerHTML =
        html;
}

loadMetrics();
loadMatches();

</script>

</body>
</html>
"#,
    )
}
#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let state = Arc::new(AppState::new());

    workers::matcher_worker::start_worker(state.clone()).await;

    let app = Router::new()
        .route("/", get(home))
        .route("/health", get(|| async { "OK" }))
        .route("/queue/join", post(api::queue::join_queue))
        .route("/metrics", get(api::metrics::get_metrics))
        .route("/matches", get(api::matches::get_matches))
        .route("/matches/details", get(api::matches::get_match_details))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("🚀 Server running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}
