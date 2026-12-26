//! Identify the reference row and Rust test that completed its comparisons.
pub fn record(row: &serde_json::Value) {
    if std::env::var_os("ALBIREO_REPORT").is_some() {
        let thread = std::thread::current();
        println!(
            "ALBIREO-OBSERVED\t{}\t{row}",
            thread.name().unwrap_or("unnamed")
        );
    }
}
