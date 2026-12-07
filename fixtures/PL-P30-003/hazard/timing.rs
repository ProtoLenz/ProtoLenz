// Hazard fixture: assumes the next ledger has a strictly larger timestamp.
fn advanced(env: &Env, last_timestamp: u64) -> bool {
    env.ledger().timestamp() > last_timestamp
}
