# age_proof

## Project Title
age_proof

## Project Description
`age_proof` is a privacy-preserving age-verification dApp built on the Stellar
network using the Soroban smart-contract platform. Most age-gated services
today (alcohol delivery, adult content, gambling, age-restricted events,
financial products, ...) force users to upload a photo of a government ID to a
centralised provider, which then stores extremely sensitive personal data and
becomes a high-value target for data breaches. `age_proof` replaces that model
with a cryptographic commitment: the user publishes only a hash of
`(date_of_birth, salt)`, a trusted issuer confirms off-chain that the user
meets an age threshold, and any third-party verifier can later ask the
contract "is this user at least 18 / 21 / 25?" — receiving a yes/no answer
without ever learning the actual date of birth. The raw DOB and salt never
touch the chain, and the issuer cannot be re-identified by verifiers.

## Project Vision
Our long-term vision is a world where proving you are "old enough" is as
simple and privacy-respecting as proving you own a wallet. `age_proof` aims
to become a reusable identity primitive for the Stellar ecosystem — a
standard interface that any age-gated dApp can plug into without needing to
build (or audit) its own KYC pipeline. Over time we envision multi-issuer
attestations (a KYC provider AND a university credential combined), time-boxed
attestations (auto-expire after N months), and zero-knowledge proof upgrades
that let users prove a threshold without even revealing which issuer signed
the attestation. The end state: verifiable, composable, user-controlled
identity on Stellar.

## Key Features
- **Privacy-preserving commitment storage** — only `SHA-256(DOB || salt)` and
  `SHA-256(salt)` are written on-chain. The actual date of birth is never
  stored, never logged, never leakable.
- **Trusted-issuer attestation model** — a registered issuer (KYC provider,
  university, employer) signs that a user meets a `min_age` threshold after
  verifying the user off-chain.
- **Boolean verification for third parties** — any verifier can call
  `verify_age(user, min_age, verifier)` and receive a single `true` / `false`
  answer, with no PII disclosure.
- **Issuer-controlled revocation** — issuers can revoke their own
  attestations and attach a short reason code (e.g. `expired`, `fraud`,
  `user_request`), so compromised or outdated credentials stop working
  immediately.
- **Simple, gas-efficient storage** — uses Soroban instance storage with
  typed `DataKey` enum keys, so reads are O(1) and contract size stays small
  for cheap deploys on Testnet.
- **No native asset handling** — the contract performs no XLM or token
  transfers, eliminating the usual DeFi attack surface and keeping the
  privacy guarantees tight.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** identity dApp — see `contracts/age_proof/src/lib.rs` for the full age_proof business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** CCSISW2MN643WOZ6SDNMR6IOQZ7LQUJJWUII6M6PVTI7QJSMSZEK7HDA
- **Explorer template:** https://stellar.expert/explorer/testnet/tx/0d322abe1a4816c0b3abb23473b7b5dd8a3ec7d6871aac650fcb2ef8a86583cb
- **Screenshot of deployed contract on Stellar Expert:**
 ![screenshot](https://ibb.co/VW9MK9J7)


## Future Scope
- **Time-boxed / expiring attestations** — add a `valid_until` ledger
  timestamp so age proofs auto-expire and force periodic re-verification.
- **Multi-issuer aggregation** — let a user combine attestations from
  multiple issuers (e.g. passport + university) to satisfy higher thresholds.
- **Zero-knowledge proof upgrade** — integrate a ZK circuit so a user can
  prove `min_age >= 18` from the on-chain commitment alone, without any
  issuer-specific metadata being revealed to the verifier.
- **Issuer registry contract** — a companion `AgeProofIssuers` contract
  that whitelists trusted issuers and supports rotating / revoking the
  authority of compromised issuers.
- **Off-chain verifier SDK** — a TypeScript SDK (Freighter-friendly) that
  wraps `verify_age` for easy integration into age-gated Stellar dApps.
- **Mainnet hardening** — full audit, additional access-control checks,
  and emergency pause switch before any production deployment.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `age_proof` (identity)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
