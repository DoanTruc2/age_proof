#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, Env, Symbol};

/// On-chain record of a minimum-age attestation issued by a trusted party.
#[contracttype]
#[derive(Clone)]
pub struct Attestation {
    /// Address of the trusted issuer that signed the attestation.
    pub issuer: Address,
    /// Minimum age (in years) the issuer is willing to vouch for.
    pub min_age: u32,
    /// Ledger timestamp at the moment the attestation was created.
    pub issued_at: u64,
    /// Whether the issuer has explicitly revoked the attestation.
    pub revoked: bool,
    /// Short reason code when an attestation is revoked (empty otherwise).
    pub revoke_reason: Symbol,
}

/// Storage keys used by the `AgeProof` contract.
#[contracttype]
pub enum DataKey {
    /// Hash commitment bound to a user (e.g. SHA-256(DOB || salt)).
    Commitment(Address),
    /// Hash of the salt used to derive the commitment, kept for re-derivation checks.
    SaltHash(Address),
    /// Latest attestation (active or revoked) stored for a user.
    Attest(Address),
}

/// `AgeProof` is a privacy-preserving age-verification contract.
///
/// Flow:
/// 1. The user publishes a cryptographic commitment of their date of birth
///    (for example `hash(DOB || salt)`) — the raw DOB never leaves the user's
///    device.
/// 2. A trusted issuer (KYC provider, university, government, employer, ...)
///    reviews the user's identity off-chain and writes a minimum-age
///    attestation on-chain.
/// 3. A verifier (an age-gated dApp, a content service, a bar, ...) can then
///    ask the contract whether the user satisfies an age threshold, without
///    ever learning the actual date of birth.
#[contract]
pub struct AgeProof;

#[contractimpl]
impl AgeProof {
    /// Submit a privacy-preserving commitment derived from the user's date of
    /// birth and a secret salt. Only the two 32-byte hashes are stored
    /// on-chain; the raw DOB and salt remain private to the user.
    pub fn submit_commitment(
        env: Env,
        user: Address,
        commitment_hash: BytesN<32>,
        salt_hash: BytesN<32>,
    ) {
        user.require_auth();

        env.storage()
            .instance()
            .set(&DataKey::Commitment(user.clone()), &commitment_hash);
        env.storage()
            .instance()
            .set(&DataKey::SaltHash(user.clone()), &salt_hash);
    }

    /// Issuer records that `user` is at least `min_age` years old. The
    /// attestation is bound to the issuer's address so it can later be
    /// revoked or re-checked.
    pub fn attest_age(env: Env, issuer: Address, user: Address, min_age: u32) {
        issuer.require_auth();

        let attestation = Attestation {
            issuer: issuer.clone(),
            min_age,
            issued_at: env.ledger().timestamp(),
            revoked: false,
            revoke_reason: Symbol::new(&env, ""),
        };

        env.storage()
            .instance()
            .set(&DataKey::Attest(user.clone()), &attestation);
    }

    /// A verifier asks whether `user` currently holds a valid (non-revoked)
    /// attestation that meets or exceeds `min_age`. The boolean answer is
    /// privacy-preserving: the user's exact date of birth is never revealed.
    pub fn verify_age(env: Env, user: Address, min_age: u32, verifier: Address) -> bool {
        verifier.require_auth();
        Self::has_attestation(env, user, min_age)
    }

    /// Issuer revokes a previously issued attestation for `user` and stores a
    /// short reason code (e.g. `"expired"`, `"fraud"`, `"user_request"`).
    /// Only the original issuer may revoke its own attestation.
    pub fn revoke_attestation(env: Env, issuer: Address, user: Address, reason: Symbol) {
        issuer.require_auth();

        let key = DataKey::Attest(user.clone());
        let mut attestation: Attestation = env
            .storage()
            .instance()
            .get(&key)
            .expect("no attestation to revoke");

        if attestation.issuer != issuer {
            panic!("only the original issuer can revoke this attestation");
        }

        attestation.revoked = true;
        attestation.revoke_reason = reason;
        env.storage().instance().set(&key, &attestation);
    }

    /// Returns the minimum-age threshold currently attested for `user`. A
    /// return value of `0` means the user has either no attestation or a
    /// revoked one.
    pub fn get_attestation(env: Env, user: Address) -> u32 {
        let attestation_opt: Option<Attestation> =
            env.storage().instance().get(&DataKey::Attest(user));

        match attestation_opt {
            Some(attestation) if !attestation.revoked => attestation.min_age,
            _ => 0,
        }
    }

    /// Returns `true` if the user has a non-revoked attestation whose
    /// `min_age` is greater than or equal to the requested `min_age`. This is
    /// the core privacy-preserving check used by verifiers.
    pub fn has_attestation(env: Env, user: Address, min_age: u32) -> bool {
        let attestation_opt: Option<Attestation> =
            env.storage().instance().get(&DataKey::Attest(user));

        match attestation_opt {
            Some(attestation) => !attestation.revoked && attestation.min_age >= min_age,
            None => false,
        }
    }
}
