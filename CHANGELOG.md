# Changelog

All notable changes are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Until the API leaves
`v1alpha1`, a breaking change is always listed under its release.

## 0.2.2 - 2026-12-13

A maintenance release: the `ssh-key` 0.7 crypto stack, dependency and tooling
updates. No change to the API, the CRD or the chart templates. Generated key
formats, defaults and the treatment of stored keys are unchanged.

### Changed

- **`ssh-key` 0.7 and the matching crypto stack:** `ssh-key` 0.7.0 with
  `rand_core` 0.10.1, `rand_chacha` 0.10.0, `getrandom` 0.4.4, `ed25519-dalek` 3.0.0,
  `curve25519-dalek` 5.1.0, `rsa` 0.10.0, `p256`/`p384` 0.14.0, `p521` 0.14.1 and
  `crypto-bigint` 0.7.12. Generated key formats, defaults and stored keys are
  unchanged (verified by the golden and adversarial SSH fixtures); no stored key
  is regenerated or rewritten on upgrade. Renovate no longer holds `rand_core` and
  `rand_chacha`.
- **`kube` 5.3.0** (5.2.0 before). Its release notes list, among others: idle
  client connections are closed when no further requests follow, pending
  scheduler items are released in FIFO order, a graceful-shutdown fix when the
  store is not ready yet, a fix for panics when parsing a duration, a fix for
  `exec` and `attach` hangs, and stricter validation of object names. The
  operator code needed no change.
- **Dependencies updated:** `clap` 4.6.10, `tokio` 1.54.2, `serde_json` (see
  Security), and a lock file maintenance (including `chrono` 0.4.46).
- **Rust toolchain 1.100.1** (1.100.0 before). The minimum supported Rust version
  is unchanged at 1.100.
- **Release tooling updated:** Helm 4.3.3, BuildKit 0.35.2, `cargo-zigbuild`
  0.24.1, `cargo-auditable` 0.7.8, `cargo-deny` 0.22.3, cosign 2.6.6,
  `taiki-e/install-action` 2.91.1 and `sigstore/cosign-installer` 4.1.4; the
  checksum-pinned release tools keep their pinned SHA-256.

### Security

- **`serde_json` updated to 1.0.157:** fixes RUSTSEC-2026-0649,
  RUSTSEC-2026-0650 and RUSTSEC-2026-0659. The operator parses the JSON of its own
  `generatedsecrets.jabbas.eu/fingerprints` and `generatedsecrets.jabbas.eu/keys`
  annotations with `serde_json`, and users with write access to Secrets can edit
  them. The yanked `serde`, `serde_core` and `serde_derive` 1.0.229 are replaced by
  1.0.230.
- **Advisory ignores removed:** the ignores for RUSTSEC-2026-0620
  (`curve25519-dalek`, fixed in 5.1.0), RUSTSEC-2026-0387 (`crypto-bigint`, fixed
  in 0.7.6) and RUSTSEC-2023-0071 (`rsa`) are gone from `cargo deny` and
  `cargo audit`: the lock file now resolves versions that neither tool reports. The
  only remaining ignore is RUSTSEC-2026-0543 (`chrono` unmaintained, dev
  dependency only). It covers every `chrono` version ("unmaintained, no safe
  upgrade"), so the ignore stays; see
  [issue 48](https://github.com/jabbas/generated-secrets-operator/issues/48) and
  [Security](docs/security.md).

### Documentation

- The digest recipe lists the platform digests (`crane`), the 0.2.1 home-lab
  test report is added, the 0.2.1 release date is set, and the documentation
  names 0.2.2. The statement on randomness in the API reference now matches
  [Security](docs/security.md): an in-process ChaCha20 generator seeded by the
  operating system.

## 0.2.1 - 2026-11-29

A maintenance release: dependency and tooling updates, no change to the API,
the CRD, the chart templates or the operator's behaviour.

### Changed

- **Rust 1.100:** the toolchain and the minimum supported Rust version are 1.100
  (1.99 before). The source was adapted to a new clippy lint of this version
  (`map_or_default`) without any change in behaviour.
- **Dependencies updated:** `jiff` 0.2.46 fixes an unsound API in its
  `jiff-core` crate (`jiff_core::util::ArrayStr`); `zeroize` 1.9.2, `clap` 4.6.9,
  and a lock file maintenance (including `regex`, `url`, `uuid`, `smallvec` and
  `pin-project`). Renovate holds `jiff` below 1.0 until kube moves to jiff 1.
- **Release tooling updated:** `cargo-deny` 0.22.0, `syft` 1.57.2, `grype`
  0.122.1, BuildKit 0.35.1, and the GitHub Actions of the workflows; every
  pinned tool keeps its SHA-256. `oras` 1.4.0 and `actionlint` 1.7.12 are new
  pinned tools (the Artifact Hub metadata workflow and the workflow linter).
- **Pull-request CI** skips changes limited to `site/`, `demo/` and
  `docs/assets/`; every push to `main` still runs all jobs, as the release gate
  requires.
- **Documentation:** contributions from outside contributors (`CONTRIBUTING.md`,
  `SECURITY.md`, issue forms, the full label and annotation names in
  `docs/security.md`, the complete `oras` command in the digest-chain recipe);
  the README is rewritten as the project's landing page, with a demo recording
  made on 0.2.0; the project website is published with GitHub Pages; the chart
  is listed on Artifact Hub, and its repository metadata is published by a
  workflow (`artifacthub-metadata.yml`); the 0.2.0 home-lab test report; the
  examples name 0.2.1.

### Security

- `cargo deny` ignores RUSTSEC-2026-0543 (`chrono` is unmaintained; no
  vulnerability) with a justification: `chrono` is reached only through the
  `kube/cel` dev-dependency used by the CEL rule tests, never in the operator
  binary. See [Security](docs/security.md).
- `kube` is updated to 5.2, which fixes RUSTSEC-2026-0600 in kube-client's
  `openssl-tls` connector (not used by the operator, which uses rustls).

## 0.2.0 - 2026-11-15

### BREAKING: renamed to Generated Secrets Operator

The project "SecretSpec Operator" is now **Generated Secrets Operator**, and the
kind `SecretSpec` is now `GeneratedSecret`. The old name collided with
cachix/secretspec; see [ADR 0006](docs/adr/0006-rename-to-generated-secrets-operator.md).
Behaviour, fields, defaults and validation are unchanged; only names change.

| Thing | Old (0.1.x) | New |
|---|---|---|
| Repository | `jabbas/secretspec-operator` | `jabbas/generated-secrets-operator` |
| API group | `secretspec.jabbas.eu` | `generatedsecrets.jabbas.eu` (`v1alpha1`) |
| Kind, plural, short name | `SecretSpec`, `secretspecs`, `ss` | `GeneratedSecret`, `generatedsecrets`, `gensecret` |
| CRD | `secretspecs.secretspec.jabbas.eu` | `generatedsecrets.generatedsecrets.jabbas.eu` |
| Image | `ghcr.io/jabbas/secretspec-operator` | `ghcr.io/jabbas/generated-secrets-operator` |
| OCI chart | `oci://ghcr.io/jabbas/charts/secretspec-operator` | `oci://ghcr.io/jabbas/charts/generated-secrets-operator` |
| HTTP repository chart | `jabbas/secretspec-operator` | `jabbas/generated-secrets-operator` |
| Install namespace in the docs | `secretspec-system` | `generated-secrets-system` |
| Label naming the managing resource | `secretspec.jabbas.eu/spec-name` | `generatedsecrets.jabbas.eu/owner-name` |
| Annotation with the managing resource UID | `secretspec.jabbas.eu/spec-uid` | `generatedsecrets.jabbas.eu/owner-uid` |
| Other annotations (`fingerprints`, `generated-at`, `keys`) | `secretspec.jabbas.eu/…` | `generatedsecrets.jabbas.eu/…` |
| `app.kubernetes.io/managed-by` value and field manager | `secretspec-operator` | `generated-secrets-operator` |
| Metrics prefix | `secretspec_` (gauge `secretspec_secretspecs`) | `generated_secrets_` (gauge `generated_secrets_resources`) |
| Fingerprint header line | `secretspec-fingerprint-v1` | `generated-secrets-fingerprint-v1` |
| cosign identity | `…/jabbas/secretspec-operator/.github/workflows/release.yml@refs/tags/<tag>` | `…/jabbas/generated-secrets-operator/.github/workflows/release.yml@refs/tags/<tag>` |

Releases 0.1.0 to 0.1.5 stay published under the old names and stay installable.

### Moving from 0.1.x

1. There is no automatic migration. The 0.2.0 operator does not recognise
   anything that 0.1.x created.
2. Uninstall the old chart (`helm uninstall secretspec-operator --namespace secretspec-system`,
   or remove its Flux `HelmRelease`).
3. Delete the old CRD if it was kept:
   `kubectl delete crd secretspecs.secretspec.jabbas.eu` (the chart sets
   `helm.sh/resource-policy: keep` when `crds.keep` is true). This also deletes
   every `SecretSpec` object that still exists, so rewrite and keep their
   manifests first.
4. Install the new chart; the documented namespace is now
   `generated-secrets-system` (see [Installation](docs/installation.md)).
5. Rewrite your manifests: `apiVersion: generatedsecrets.jabbas.eu/v1alpha1`
   and `kind: GeneratedSecret`.

**Why 0.1.x Secrets are not adopted.** The operator adopts and updates only
Secrets that carry its own label and annotations, and a 0.1.x Secret carries the
old `secretspec.jabbas.eu/…` ones. Adopting them would need code that reads the
old names, and ADR 0006 rejects that code. The fingerprints on a 0.1.x Secret
also use the old header line and are never read.

**What `Retain` leaves behind.** A Secret of a `SecretSpec` with
`deletionPolicy: Retain` survives as a plain Secret that the new operator does
not manage. A `GeneratedSecret` with the same name reports `Conflict` until you
delete or rename the old Secret. With `deletionPolicy: Delete` (the default),
the Secret is garbage-collected together with the `SecretSpec`, so deleting the
old objects removes it.

### Added

- Artifact Hub metadata in the chart (`artifacthub.io/*` annotations: category,
  operator capabilities, the `GeneratedSecret` CRD with an example, the image
  to scan and links), in preparation for listing the OCI chart on Artifact Hub.

### Changed

- The workspace declares Rust 1.99 as its minimum version (the toolchain it is
  built with; 1.89 was never tested). This lets dependency updates such as kube
  5.1, which needs Rust 1.95, stay in the lock file. `Cargo.lock` moves kube to
  5.1 and brings its new `parking_lot` 0.13 stack (`lock_api` 0.5,
  `parking_lot_core` 0.10, `redox_syscall` 0.9). Renovate now proposes Rust
  toolchain updates.

## 0.1.5 - 2026-11-08

### Fixed

- The HTTP Helm repository index is updated again for every release (it was
  skipped since the release-candidate promotion change). `0.1.4-rc.1` is
  therefore missing from the index; that is fine, it is superseded by
  `0.1.4-rc.2`. A new check (`release-graph-check.sh`, in the `release-scripts`
  CI job) fails a pull request when a release job after a mode-dependent job has
  no explicit `if:`.

### Changed

- **Dependencies: kube 4 → 5 and k8s-openapi 0.28 → 0.29.** The operator code
  needed no change and behaviour is the same. The minimum supported Kubernetes
  version stays **1.34**: the workspace still selects the `v1_34` feature of
  k8s-openapi, which 0.29 keeps (it now covers 1.33 to 1.37; 0.28 covered 1.32
  to 1.36). The minimum Rust version stays 1.89. Renovate now updates `kube` and
  `k8s-openapi` together in one pull request.
- **Cargo dependencies refreshed** (minor and patch updates and a lock file
  maintenance). `cargo deny` allows the `Apache-2.0 WITH LLVM-exception` licence
  for the build-time crate `ar_archive_writer` only, and no longer allows
  `CC0-1.0`, which no dependency uses any more.
- **The chart is tested and packaged with Helm 4** (v4.3.1; CI and the release
  workflow used Helm 3.22.1 before). Helm 3 (3.8 or newer for OCI) should still
  work, but it is no longer tested. [Installation](docs/installation.md#requirements)
  now says so.
- **Release tooling updated:** syft 1.57.0, grype 0.121.2, yq 4.54.2,
  cargo-zigbuild 0.24.0, ziglang 0.17.1, BuildKit 0.34.2, cosign-installer 4.1.3,
  and the GitHub Actions of the workflows; every pinned tool keeps its SHA-256.
  `rand_core` and `rand_chacha` are held on their current minor versions until
  `ssh-key` 0.7.
- Documentation: the examples name 0.1.5; the 0.1.4 home-lab test report.

## 0.1.4 - 2026-11-01

### Changed

- **A final release publishes the release candidate's image unchanged.** Until
  now a final tag `X.Y.Z` rebuilt the image, so the digest differed from the
  tested `X.Y.Z-rc.N` (0.1.3 is `da975fd7…`, the home-lab-tested 0.1.3-rc.2 is
  `dd4bd53b…`). Now the release workflow promotes the candidate that is tagged
  on the same commit: the same digest, signed and attested again with the
  identity of the final tag, after the candidate's own signature, platforms and
  labels are verified and the image is scanned again. The chart is packaged
  again and checked to equal the candidate's chart except for its version. A
  final tag without a candidate fails, unless its message has a
  `rebuild: <reason>` line (emergency release). See
  [ADR 0005](docs/adr/0005-promote-release-candidates.md) and
  [Development](docs/development.md#tag).
- **Images are labelled with the base version.** `org.opencontainers.image.version`
  is `X.Y.Z` for release candidates too (it was `X.Y.Z-rc.N`), so a promoted
  image is consistent.
- **Renovate tracks the release and CI tool pins** (cosign, syft, grype, crane,
  yq, helm, kind and its node images, the cargo tools, ziglang, BuildKit). A
  version bump without its pinned SHA-256 now fails in the pull request (the
  new `release-pins` CI job), with an error that names the variable to update.
  Renovate never proposes a runner image change or a cosign major.
- **Release error messages escape registry data.** Values read from the
  registry or the GitHub API (image labels and annotations, tag digests, helm
  output) can no longer inject a workflow command into the run log.
- **The licence bundle tool no longer panics on a malformed SPDX expression.**
  `cargo xtask licenses` reports a parse error for an expression that ends in
  `WITH` instead of crashing.
- Documentation fixes: the lease RBAC in the design (§9), the 0.1.3 home-lab
  report.

## 0.1.3 - 2026-11-01

### Fixed

- **No warnings or retries when a namespace containing SecretSpecs is deleted.**
  While a namespace is terminating, Kubernetes refuses to create the Secret
  (`403 Forbidden`, cause `NamespaceTerminating`). The operator used to log
  about 15 `WARN` lines per namespace (apply failed, "reconcile failed;
  retrying", event publishing failed), write an `ApplyFailed` status and retry
  every 30 s. It now recognises that cause, logs once at `debug`, writes no
  status, publishes no event and does not retry. Every other `403` (for example
  missing RBAC) is reported as `ApplyFailed` as before.
- **The CRD schema no longer uses the non-standard `uint16` format.** schemars
  derived `format: uint16` for the eleven `u16` properties (`length`, `bytes`
  and the `require` counts); Kubernetes ignores it, but Helm 4 printed
  `unrecognized format "uint16"` on every install. The `minimum`/`maximum`
  bounds are unchanged, so validation is unchanged.

### Changed

- **Docs:** [Operations](docs/operations.md#debugging-inside-the-pod) has a
  non-interactive `kubectl debug` example (`-i` plus a command), with the
  harmless `couldn't attach … falling back to streaming logs` message and the
  advice to pin the busybox image by digest.

## 0.1.2 - 2026-10-26

### Added

- **[ADR 0003](docs/adr/0003-scratch-base-image.md)** records the decision to
  build the image from scratch, and
  [Operations](docs/operations.md#debugging-inside-the-pod) documents debugging
  with an ephemeral container (`kubectl debug … --target=operator
  --profile=restricted`; the `restricted` profile is needed in namespaces that
  enforce the Pod Security Standard `restricted`).

### Changed

- **The image is now built `FROM scratch`** instead of
  `gcr.io/distroless/static-debian12:nonroot`: it contains only the static
  operator binary and `/licenses/`. Distroless stopped building its `debian12`
  images, so the digest-pinned base was frozen and unpatched. The binary needs
  nothing from a base image when run by the chart (in-cluster the API server
  CA comes from the mounted ServiceAccount, so no system CA bundle is needed;
  UTC only, no disk writes, numeric user `65532:65532`). Running the image
  against a cluster whose kubeconfig has no explicit CA is not supported, as
  there are no system CA roots. The SBOM and the vulnerability scan now cover
  only the crates compiled into the binary; there is no OS layer. There is
  still no shell: use `kubectl debug` for an ephemeral debug container. The
  `0.1.0` and `0.1.1` images keep the frozen distroless `debian12` base.
  Renovate no longer tracks the Containerfile.

## 0.1.1 - 2026-10-26

### Added

- **HTTP Helm repository.** The chart is also published to the classic Helm
  repository `https://jabbas.github.io/helm-charts` (`helm repo add jabbas
  https://jabbas.github.io/helm-charts`), next to the cosign-signed OCI chart.
  The index points at the release assets of this repository. It is not signed
  and neither Helm nor Flux verifies it; the release workflow asserts that each
  package is byte-identical to the signed OCI chart layer, and
  [Installation](docs/installation.md#what-is-and-is-not-verified) shows how to
  verify the digest chain. `0.1.0`, `0.1.0-rc.1` and `0.1.0-rc.2` are already
  listed.
- **Third-party licence texts in the image** at `/licenses/` (the project
  `LICENSE` and `NOTICE` plus the licence texts of the 243 crates compiled
  in), generated by `cargo xtask licenses`.
- **OCI source annotation** (`org.opencontainers.image.source`) on the image
  index, so registries link the image to this repository.

### Fixed

- **A `Conflict` is re-checked about every minute.** A foreign Secret or a
  type mismatch blocking the target name used to be noticed only at the next
  periodic resync, because the Secret watch sees only labelled Secrets. Status,
  events and fingerprints are unchanged.
- **The leader-election renewal retry wait is clamped to the lease tenure
  deadline.** After a failed renewal the keeper could wait up to a second past
  the deadline before noticing the loss of leadership.

### Changed

- **`ctutils` patched for RUSTSEC-2026-0385** (dependency update, no change in
  behaviour).
- **Release tags and image tags drop the `v` prefix from 0.1.1 on.** Releases
  are tagged `X.Y.Z` and `X.Y.Z-rc.N` (plain semver), the image is
  `ghcr.io/jabbas/secretspec-operator:X.Y.Z`, the signing identity is
  `…/release.yml@refs/tags/X.Y.Z`, and the chart's default image tag is its
  `appVersion` unchanged. `0.1.0` stays published under the legacy tag `v0.1.0`
  (image `:v0.1.0`).

## 0.1.0 - 2026-10-23

First release.

### Added

- **`SecretSpec` custom resource** (`secretspec.jabbas.eu/v1alpha1`, short name
  `ss`), validated at apply time by the CRD schema and CEL rules. One
  `SecretSpec` declares exactly one of:
  - `fields`: random strings (length, `alphanumeric` / `ascii` / `hex` /
    `custom` character sets, `exclude`, per-class `require`, `prefix`,
    `suffix`) and random bytes encoded as `hex`, `base64`, `base64url` or
    `base32`;
  - `sshKeyPair`: ed25519 (default), RSA (2048, 3072, 4096) or ECDSA (P-256,
    P-384, P-521) in OpenSSH format;
  - `basicAuth`: username, generated password and a bcrypt `htpasswd` line.
- **Stable values.** A value is generated once and changes only when its
  definition changes, when the Secret or a key is deleted, or when a configured
  rotation is due. Operator restarts and upgrades, identical re-applies, cache
  loss and leader changes never change a value. Defaults and the fingerprint
  format are frozen for `v1alpha1` and guarded by golden tests.
- **Per-key regeneration, `keys.*` renames that move values, literal `data`**
  copied verbatim, `secret.type` (including `kubernetes.io/basic-auth` and
  `kubernetes.io/ssh-auth`), `secret.labels` and `secret.annotations`.
- **Scheduled rotation** (`rotation.interval`, `1h` to `3650d`). Manual
  rotation by deleting the Secret or a key.
- **`deletionPolicy`:** `Delete` (default, owner reference) or `Retain`
  (no owner, no finalizer), with adoption of a retained Secret by a re-created
  `SecretSpec`.
- **Status and Events** for everything detectable only at runtime:
  `Ready` reasons `Generated`, `Conflict`, `InvalidSpec`, `ApplyFailed`,
  `GenerationFailed` and `WaitingForGarbageCollection`; Events `Generated`,
  `Regenerated`, `Rotated`, `Adopted`, `LowEntropy`, `FingerprintsReset`,
  `AnchorReset`, `PasswordTruncated` and the warnings for the reasons above.
- **Operator** written in Rust: server-side apply, metadata-only watch of
  managed Secrets, lease-based leader election, Prometheus metrics
  (`secretspec_reconcile_total`, `secretspec_reconcile_duration_seconds`,
  `secretspec_generations_total`, `secretspec_secretspecs`,
  `secretspec_next_rotation_timestamp_seconds`), `/healthz` and `/readyz`,
  structured JSON logs that never contain values.
- **Helm chart** `oci://ghcr.io/jabbas/charts/secretspec-operator`: CRD rendered
  as a template (upgraded with the chart, kept on uninstall by default),
  cluster mode (ClusterRole) and namespace mode (a Role per namespace), registry
  mirror, pull secrets and digest pinning, `ServiceMonitor`, Pod Security
  `restricted`, values schema.
- **Image** `ghcr.io/jabbas/secretspec-operator` for `linux/amd64` and
  `linux/arm64`, a static binary on a distroless image. Version tags only, no
  `latest`.
- **Release signing:** cosign keyless signatures for the image and the chart
  and a signed SPDX SBOM attestation per platform image. The SBOM lists the
  Rust crates (the binary embeds its dependency list) and the base image
  packages.
- **Documentation and seven examples.**

### Compatibility

- Kubernetes 1.34 and newer.
- Licence: Apache-2.0.
