// SPDX-License-Identifier: Apache-2.0

//! Helpers shared by the integration tests.

#![allow(dead_code)]
// Test helpers report through panics.
#![allow(clippy::expect_used)]

use std::collections::BTreeMap;
use std::time::Duration;

use generated_secrets_api::v1alpha1::{GeneratedSecret, GeneratedSecretSpec};
use generated_secrets_core::plan::{Plan, SecretAction};
use jiff::Timestamp;
use k8s_openapi::api::core::v1::Secret;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use rand_chacha::ChaCha20Rng;
use rand_core::{CryptoRng, SeedableRng};

/// A deterministic cryptographic RNG for reproducible tests.
pub fn seeded_rng(seed: u64) -> impl CryptoRng {
    ChaCha20Rng::seed_from_u64(seed)
}

/// Name of the `GeneratedSecret` built by [`generated_secret`].
pub const OWNER_NAME: &str = "db";
/// Namespace of the `GeneratedSecret` built by [`generated_secret`].
pub const OWNER_NAMESPACE: &str = "apps";
/// UID of the `GeneratedSecret` built by [`generated_secret`].
pub const OWNER_UID: &str = "11111111-2222-3333-4444-555555555555";

/// A `GeneratedSecret` named [`OWNER_NAME`] in [`OWNER_NAMESPACE`] with UID
/// [`OWNER_UID`] and generation 1, whose `spec` is the given YAML.
///
/// # Panics
/// The YAML is not a valid `GeneratedSecretSpec`.
pub fn generated_secret(yaml: &str) -> GeneratedSecret {
    let body: GeneratedSecretSpec = serde_norway::from_str(yaml).expect("manifest deserializes");
    let mut spec = GeneratedSecret::new(OWNER_NAME, body);
    spec.metadata.namespace = Some(OWNER_NAMESPACE.to_owned());
    spec.metadata.uid = Some(OWNER_UID.to_owned());
    spec.metadata.generation = Some(1);
    spec
}

/// The fixed "now" of the planner tests.
///
/// # Panics
/// Never: the literal is a valid timestamp.
pub fn now() -> Timestamp {
    "2026-10-19T12:00:00Z".parse().expect("timestamp")
}

/// Seconds in a day.
pub const DAY: u64 = 86_400;

/// [`now`] plus `days`.
pub fn later(days: u64) -> Timestamp {
    now()
        .checked_add(Duration::from_secs(days * DAY))
        .expect("in range")
}

/// [`now`] minus `days`.
pub fn earlier(days: u64) -> Timestamp {
    now()
        .checked_sub(Duration::from_secs(days * DAY))
        .expect("in range")
}

/// The Secret `plan` applies.
///
/// # Panics
/// The plan does not apply a Secret.
pub fn applied(plan: &Plan) -> Secret {
    match &plan.action {
        SecretAction::Apply(secret) => (**secret).clone(),
        other => panic!("expected Apply, got {other:?}"),
    }
}

/// The event reasons of `plan`, in order.
pub fn reasons(plan: &Plan) -> Vec<&'static str> {
    plan.events.iter().map(|event| event.reason).collect()
}

/// The value stored under `key`.
///
/// # Panics
/// The Secret has no such key.
pub fn value<'a>(secret: &'a Secret, key: &str) -> &'a [u8] {
    &secret.data.as_ref().expect("data")[key].0
}

/// The annotation `key` of `secret`.
pub fn annotation<'a>(secret: &'a Secret, key: &str) -> Option<&'a str> {
    secret
        .metadata
        .annotations
        .as_ref()
        .and_then(|map| map.get(key))
        .map(String::as_str)
}

/// The spec after the controller wrote `plan`'s status.
pub fn with_status(mut spec: GeneratedSecret, plan: &Plan) -> GeneratedSecret {
    spec.status = Some(plan.status.clone());
    spec
}

/// `spec` at the next generation, after the controller wrote `plan`'s status.
pub fn next_generation(mut spec: GeneratedSecret, plan: &Plan) -> GeneratedSecret {
    spec.metadata.generation = spec.metadata.generation.map(|generation| generation + 1);
    with_status(spec, plan)
}

/// A string map from pairs.
pub fn string_map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

/// A Secret named [`OWNER_NAME`] with the given labels and string data.
pub fn foreign_secret(labels: &[(&str, &str)], data: &[(&str, &str)]) -> Secret {
    Secret {
        metadata: ObjectMeta {
            name: Some(OWNER_NAME.to_owned()),
            namespace: Some(OWNER_NAMESPACE.to_owned()),
            labels: Some(string_map(labels)),
            ..ObjectMeta::default()
        },
        data: Some(
            data.iter()
                .map(|(k, v)| {
                    (
                        (*k).to_owned(),
                        k8s_openapi::ByteString(v.as_bytes().to_vec()),
                    )
                })
                .collect(),
        ),
        ..Secret::default()
    }
}
