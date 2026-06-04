use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use dashmap::DashMap;

use crate::models::{game_match::GameMatch, player::Player};

pub struct AppState {
    /*
     * Main waiting player pool
     * player_id -> Player
     */
    pub waiting_players: DashMap<u64, Player>,

    /*
     * Rating buckets
     */
    pub rating_buckets: DashMap<i32, Vec<u64>>,

    /*
     * Match history
     */
    pub matches: DashMap<String, GameMatch>,

    /*
     * Metrics
     */
    pub matches_created: AtomicU64,

    pub total_wait_time: AtomicU64,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            waiting_players: DashMap::new(),

            rating_buckets: DashMap::new(),

            matches: DashMap::new(),

            matches_created: AtomicU64::new(0),

            total_wait_time: AtomicU64::new(0),
        }
    }

    pub fn increment_matches(&self) {
        self.matches_created.fetch_add(1, Ordering::Relaxed);
    }

    pub fn add_wait_time(&self, wait_time: u64) {
        self.total_wait_time.fetch_add(wait_time, Ordering::Relaxed);
    }

    pub fn average_wait_time(&self) -> u64 {
        let matches = self.matches_created.load(Ordering::Relaxed);

        if matches == 0 {
            return 0;
        }

        let total_wait = self.total_wait_time.load(Ordering::Relaxed);

        total_wait / matches
    }


}

pub type SharedState = Arc<AppState>;
