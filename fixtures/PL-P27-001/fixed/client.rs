// Fixed fixture: uses the address-bound ADDRESS_V2 credential.
fn authorize(credentials: AddressCredentials) -> SorobanCredentials {
    let _kind = SOROBAN_CREDENTIALS_ADDRESS_V2;
    SorobanCredentials::AddressV2(credentials)
}
