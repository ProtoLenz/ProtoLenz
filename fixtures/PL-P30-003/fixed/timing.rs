// Fixed fixture: detects that the timestamp changed without assuming order.
fn changed(env: &Env, last_timestamp: u64) -> bool {
    env.ledger().timestamp() != last_timestamp
}
