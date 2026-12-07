#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, panic_with_error, Address,
    BytesN, Env, Vec,
};

// Ledger-count TTL policy. Soroban ledgers close about every five seconds, so
// 17,280 ledgers is roughly one day. Writes extend persistent entries to about
// 120 days and renew when fewer than 30 days remain.
const DAY_IN_LEDGERS: u32 = 17_280;
const TTL_THRESHOLD: u32 = DAY_IN_LEDGERS * 30;
const TTL_EXTEND: u32 = DAY_IN_LEDGERS * 120;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    PendingAdmin,
    Threshold,
    AttesterCount,
    Attester(Address),
    Report(u32, u32),
    Latest(u32),
    Attestation(u32, u32, Address),
    DigestCount(u32, u32, BytesN<32>),
    DigestStats(u32, u32, BytesN<32>),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stats {
    pub findings: u32,
    pub critical: u32,
    pub high: u32,
    pub medium: u32,
    pub low: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportRecord {
    pub digest: BytesN<32>,
    pub stats: Stats,
    pub attestations: u32,
    pub finalized: bool,
    pub conflicts: Vec<BytesN<32>>,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidThreshold = 1,
    NoAttesters = 2,
    UnauthorizedAttester = 3,
    DuplicateAttestation = 4,
    ThresholdExceedsAttesters = 5,
    NoPendingAdmin = 6,
    NoAdmin = 7,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finalized {
    #[topic]
    pub protocol: u32,
    pub epoch: u32,
    pub digest: BytesN<32>,
    pub attestations: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Conflict {
    #[topic]
    pub protocol: u32,
    pub epoch: u32,
    pub digest: BytesN<32>,
    pub attester: Address,
}

#[contract]
pub struct ReadinessRegistry;

#[contractimpl]
impl ReadinessRegistry {
    pub fn __constructor(env: Env, admin: Address, threshold: u32, attesters: Vec<Address>) {
        admin.require_auth();
        if attesters.is_empty() {
            panic_with_error!(&env, Error::NoAttesters);
        }
        if threshold == 0 {
            panic_with_error!(&env, Error::InvalidThreshold);
        }

        let mut unique = 0u32;
        for index in 0..attesters.len() {
            let attester = attesters.get(index).unwrap();
            if !is_attester(&env, &attester) {
                set_attester(&env, &attester);
                unique += 1;
            }
        }
        if unique == 0 {
            panic_with_error!(&env, Error::NoAttesters);
        }
        if threshold > unique {
            panic_with_error!(&env, Error::ThresholdExceedsAttesters);
        }

        set_persistent(&env, &DataKey::Admin, &admin);
        set_persistent(&env, &DataKey::Threshold, &threshold);
        set_persistent(&env, &DataKey::AttesterCount, &unique);
    }

    /// Submit one attestation. The attester must be registered and must
    /// authorize this call. Each attester may attest once per (protocol,
    /// epoch).
    pub fn attest(
        env: Env,
        attester: Address,
        protocol: u32,
        epoch: u32,
        digest: BytesN<32>,
        stats: Stats,
    ) {
        attester.require_auth();
        if !is_attester(&env, &attester) {
            panic_with_error!(&env, Error::UnauthorizedAttester);
        }

        let attestation_key = DataKey::Attestation(protocol, epoch, attester.clone());
        if env.storage().persistent().has(&attestation_key) {
            panic_with_error!(&env, Error::DuplicateAttestation);
        }
        set_persistent(&env, &attestation_key, &digest);

        let count_key = DataKey::DigestCount(protocol, epoch, digest.clone());
        let count: u32 = env.storage().persistent().get(&count_key).unwrap_or(0u32) + 1;
        set_persistent(&env, &count_key, &count);

        let stats_key = DataKey::DigestStats(protocol, epoch, digest.clone());
        if !env.storage().persistent().has(&stats_key) {
            set_persistent(&env, &stats_key, &stats);
        }
        // The first stats submitted for a digest are retained. Later
        // attestations with the same digest cannot rewrite them.
        let canonical_stats: Stats = env
            .storage()
            .persistent()
            .get(&stats_key)
            .unwrap_or_else(|| stats.clone());

        let report_key = DataKey::Report(protocol, epoch);
        let mut report: ReportRecord =
            env.storage()
                .persistent()
                .get(&report_key)
                .unwrap_or(ReportRecord {
                    digest: digest.clone(),
                    stats: canonical_stats.clone(),
                    attestations: 0,
                    finalized: false,
                    conflicts: Vec::new(&env),
                });

        let digest_changed = report.digest != digest;
        if !digest_changed {
            report.attestations = count;
        } else if report.finalized {
            add_conflict(&mut report, &digest);
        } else {
            let leading_count_key = DataKey::DigestCount(protocol, epoch, report.digest.clone());
            let leading_count: u32 = env
                .storage()
                .persistent()
                .get(&leading_count_key)
                .unwrap_or(0u32);
            let should_lead = count > leading_count
                || (count == leading_count && digest.to_array() < report.digest.to_array());

            add_conflict(&mut report, &digest);
            if should_lead {
                report.digest = digest.clone();
                report.stats = canonical_stats;
                report.attestations = count;
            }
        }

        if !report.finalized && report.attestations >= read_threshold(&env) {
            report.finalized = true;
            Finalized {
                protocol,
                epoch,
                digest: report.digest.clone(),
                attestations: report.attestations,
            }
            .publish(&env);

            let latest_key = DataKey::Latest(protocol);
            let latest: u32 = env.storage().persistent().get(&latest_key).unwrap_or(0u32);
            if epoch >= latest {
                set_persistent(&env, &latest_key, &epoch);
            }
        } else if digest_changed {
            Conflict {
                protocol,
                epoch,
                digest,
                attester,
            }
            .publish(&env);
        }

        set_persistent(&env, &report_key, &report);
    }

    pub fn get_report(env: Env, protocol: u32, epoch: u32) -> Option<ReportRecord> {
        env.storage()
            .persistent()
            .get(&DataKey::Report(protocol, epoch))
    }

    pub fn latest(env: Env, protocol: u32) -> Option<ReportRecord> {
        let epoch: Option<u32> = env.storage().persistent().get(&DataKey::Latest(protocol));
        match epoch {
            Some(epoch) => env
                .storage()
                .persistent()
                .get(&DataKey::Report(protocol, epoch)),
            None => None,
        }
    }

    pub fn propose_admin(env: Env, new_admin: Address) {
        require_admin(&env);
        set_persistent(&env, &DataKey::PendingAdmin, &new_admin);
    }

    pub fn accept_admin(env: Env) {
        let key = DataKey::PendingAdmin;
        let pending: Address = match env.storage().persistent().get(&key) {
            Some(pending) => pending,
            None => panic_with_error!(&env, Error::NoPendingAdmin),
        };
        pending.require_auth();
        set_persistent(&env, &DataKey::Admin, &pending);
        env.storage().persistent().remove(&key);
    }

    pub fn add_attester(env: Env, attester: Address) {
        require_admin(&env);
        if !is_attester(&env, &attester) {
            set_attester(&env, &attester);
            let count = read_attester_count(&env) + 1;
            set_persistent(&env, &DataKey::AttesterCount, &count);
        }
    }

    pub fn remove_attester(env: Env, attester: Address) {
        require_admin(&env);
        if is_attester(&env, &attester) {
            let count = read_attester_count(&env);
            if count.saturating_sub(1) < read_threshold(&env) {
                panic_with_error!(&env, Error::ThresholdExceedsAttesters);
            }
            env.storage()
                .persistent()
                .remove(&DataKey::Attester(attester));
            set_persistent(&env, &DataKey::AttesterCount, &(count - 1));
        }
    }

    pub fn set_threshold(env: Env, new_threshold: u32) {
        require_admin(&env);
        let count = read_attester_count(&env);
        if new_threshold == 0 || new_threshold > count {
            panic_with_error!(&env, Error::InvalidThreshold);
        }
        set_persistent(&env, &DataKey::Threshold, &new_threshold);
    }

    pub fn admin(env: Env) -> Address {
        read_admin(&env)
    }

    pub fn threshold(env: Env) -> u32 {
        read_threshold(&env)
    }

    pub fn attester_count(env: Env) -> u32 {
        read_attester_count(&env)
    }

    pub fn is_registered(env: Env, attester: Address) -> bool {
        is_attester(&env, &attester)
    }
}

fn set_persistent<V>(env: &Env, key: &DataKey, value: &V)
where
    V: soroban_sdk::IntoVal<Env, soroban_sdk::Val> + soroban_sdk::TryFromVal<Env, soroban_sdk::Val>,
{
    env.storage().persistent().set(key, value);
    env.storage()
        .persistent()
        .extend_ttl(key, TTL_THRESHOLD, TTL_EXTEND);
}

fn read_admin(env: &Env) -> Address {
    env.storage()
        .persistent()
        .get(&DataKey::Admin)
        .unwrap_or_else(|| panic_with_error!(env, Error::NoAdmin))
}

fn require_admin(env: &Env) {
    read_admin(env).require_auth();
}

fn read_threshold(env: &Env) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::Threshold)
        .unwrap_or(1u32)
}

fn read_attester_count(env: &Env) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::AttesterCount)
        .unwrap_or(0u32)
}

fn is_attester(env: &Env, attester: &Address) -> bool {
    env.storage()
        .persistent()
        .get(&DataKey::Attester(attester.clone()))
        .unwrap_or(false)
}

fn set_attester(env: &Env, attester: &Address) {
    set_persistent(env, &DataKey::Attester(attester.clone()), &true);
}

fn add_conflict(report: &mut ReportRecord, digest: &BytesN<32>) {
    if report.digest == *digest {
        return;
    }
    for index in 0..report.conflicts.len() {
        if report.conflicts.get(index).unwrap() == *digest {
            return;
        }
    }
    report.conflicts.push_back(digest.clone());
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::storage::Persistent as _;
    use soroban_sdk::testutils::Address as _;

    fn stats() -> Stats {
        Stats {
            findings: 4,
            critical: 0,
            high: 1,
            medium: 2,
            low: 1,
        }
    }

    fn digest(env: &Env, byte: u8) -> BytesN<32> {
        BytesN::from_array(env, &[byte; 32])
    }

    fn setup() -> (
        Env,
        ReadinessRegistryClient<'static>,
        Address,
        Address,
        Address,
        Address,
    ) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let a1 = Address::generate(&env);
        let a2 = Address::generate(&env);
        let a3 = Address::generate(&env);
        let mut attesters = Vec::new(&env);
        attesters.push_back(a1.clone());
        attesters.push_back(a2.clone());
        attesters.push_back(a3.clone());
        let contract_id = env.register(ReadinessRegistry, (admin.clone(), 2u32, attesters));
        let client = ReadinessRegistryClient::new(&env, &contract_id);
        (env, client, admin, a1, a2, a3)
    }

    #[test]
    fn threshold_finalizes_matching_digest() {
        let (env, client, _admin, a1, a2, _a3) = setup();
        let report_digest = digest(&env, 1);

        client.attest(&a1, &30, &1, &report_digest, &stats());
        assert!(!client.get_report(&30, &1).unwrap().finalized);

        client.attest(&a2, &30, &1, &report_digest, &stats());
        let report = client.get_report(&30, &1).unwrap();
        assert!(report.finalized);
        assert_eq!(report.digest, report_digest);
        assert_eq!(report.attestations, 2);
        assert_eq!(client.latest(&30).unwrap().digest, report_digest);
    }

    #[test]
    fn conflicting_digests_are_recorded_without_overwriting_a_finalized_report() {
        let (env, client, _admin, a1, a2, a3) = setup();
        let first = digest(&env, 1);
        let second = digest(&env, 2);

        client.attest(&a1, &30, &1, &first, &stats());
        client.attest(&a2, &30, &1, &second, &stats());

        let report = client.get_report(&30, &1).unwrap();
        assert!(!report.finalized);
        assert_eq!(report.digest, first);
        assert_eq!(report.conflicts.len(), 1);
        assert_eq!(report.conflicts.get(0).unwrap(), second);

        client.attest(&a3, &30, &1, &first, &stats());
        let report = client.get_report(&30, &1).unwrap();
        assert!(report.finalized);
        assert_eq!(report.digest, first);

        let fourth = Address::generate(&env);
        client.add_attester(&fourth);
        client.set_threshold(&4u32);
        client.attest(&fourth, &30, &1, &second, &stats());
        let report = client.get_report(&30, &1).unwrap();
        assert!(report.finalized);
        assert_eq!(report.digest, first);
        assert_eq!(report.conflicts.len(), 1);
    }

    #[test]
    fn duplicate_attestation_is_rejected() {
        let (env, client, _admin, a1, _a2, _a3) = setup();
        client.attest(&a1, &30, &1, &digest(&env, 1), &stats());
        assert!(client
            .try_attest(&a1, &30, &1, &digest(&env, 1), &stats())
            .is_err());
    }

    #[test]
    fn unauthorized_attester_is_rejected() {
        let (env, client, _admin, _a1, _a2, _a3) = setup();
        let outsider = Address::generate(&env);
        assert!(client
            .try_attest(&outsider, &30, &1, &digest(&env, 1), &stats())
            .is_err());
    }

    #[test]
    fn admin_handover_is_two_step() {
        let (_env, client, _admin, a1, _a2, _a3) = setup();
        client.propose_admin(&a1);
        client.accept_admin();
        assert_eq!(client.admin(), a1);
    }

    #[test]
    fn threshold_bounds_are_enforced() {
        let (_env, client, _admin, _a1, _a2, _a3) = setup();
        assert!(client.try_set_threshold(&0u32).is_err());
        assert!(client.try_set_threshold(&4u32).is_err());

        client.set_threshold(&3u32);
        assert_eq!(client.threshold(), 3);
    }

    #[test]
    fn removing_an_attester_cannot_drop_below_threshold() {
        let (_env, client, _admin, _a1, a2, a3) = setup();
        client.set_threshold(&3u32);
        assert!(client.try_remove_attester(&a3).is_err());
        assert!(client.try_remove_attester(&a2).is_err());
    }

    #[test]
    fn writes_extend_persistent_ttl() {
        let (env, client, _admin, a1, _a2, _a3) = setup();
        client.attest(&a1, &30, &1, &digest(&env, 1), &stats());
        let key = DataKey::Attestation(30, 1, a1);
        let ttl = env.as_contract(&client.address, || env.storage().persistent().get_ttl(&key));
        assert!(ttl > 0);
    }
}
