// Hazard fixture: constructs the legacy address credential.
fn authorize(credentials: AddressCredentials) -> SorobanCredentials {
    let _kind = SOROBAN_CREDENTIALS_ADDRESS;
    SorobanCredentials::Address(credentials)
}
