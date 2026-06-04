pub fn allowed_range(wait_seconds: u64) -> i32 {
    match wait_seconds {
        0..=10 => 50,

        11..=20 => 100,

        21..=30 => 200,

        _ => 400,
    }
}
