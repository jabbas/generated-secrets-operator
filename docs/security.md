# Security

This document describes what the operator protects, what it is allowed to do,
what it keeps in memory, and how to verify and report on it.

## Threat model

**Assets.** The generated values (passwords, tokens, keys), and the integrity of
the Secrets they live in.

**Roles.**

- *Platform team:* installs the operator, owns its RBAC and scope.
- *Application developers:* may create `GeneratedSecret`s in their namespaces, but do
  not necessarily have access to Secrets.
- *Everyone else in the cluster:* must not get values they were not already
  allowed to read.

**What the design defends against**

- **Accidental credential loss or rotation.** Values change only for the reasons
  in the [behaviour table](api-reference.md#behaviour-table) — never on a
  restart, upgrade, cache loss, leader change or re-apply of an identical
  manifest. A golden test pins the fingerprint format.
- **The operator being talked into touching a Secret it did not create.** It
  writes only Secrets that carry its `app.kubernetes.io/managed-by` and
  `generatedsecrets.jabbas.eu/owner-name` labels (or that do not exist). Any
  other Secret with the target name yields a `Conflict` and is left alone, never
  adopted.
- **Privilege escalation through the `GeneratedSecret` API.** Anyone who may create
  `GeneratedSecret`s can make the operator create Secrets in that namespace, so
  `secret.type` is limited to `Opaque`, `kubernetes.io/basic-auth`,
  `kubernetes.io/ssh-auth` and custom types outside `kubernetes.io/`; service
  account tokens, bootstrap tokens and other built-in types, whose contracts the
  operator does not implement, are rejected. Labels and annotations under
  `generatedsecrets.jabbas.eu/` and `app.kubernetes.io/managed-by` cannot be set from a
  `GeneratedSecret`, so a spec cannot forge the markers the operator trusts.
- **Value leaks through observability.** See
  [Value redaction](#value-redaction-guarantees).
- **Weak randomness and bias.** Values come from the OS CSPRNG with rejection
  sampling; the operator warns (`LowEntropy`) below 128 bits.
- **Supply-chain tampering.** Signed multi-arch image and chart, an SBOM
  attestation, pinned CI actions, and `cargo-deny` / `cargo-audit` checks
  ([below](#release-signing-and-sbom)).

**What it does not defend against**

- **A compromised operator.** The pod can read the Secrets in its scope (below)
  and write Secrets there. Namespace mode limits that to the listed namespaces;
  the chart does not request more.
- **Anyone who can read Secrets or etcd.** Generated values are ordinary Secrets.
  Enable [encryption at rest](https://kubernetes.io/docs/tasks/administer-cluster/encrypt-data/)
  and restrict `get`/`list` on Secrets as you would for any Secret.
- **API-server audit logs** configured to record request or response bodies of
  Secrets: they would contain the values the operator writes and reads. Keep
  Secrets at `Metadata` level in your audit policy.
- **Confidentiality of `spec.data`.** Literals in `data` are stored in the
  `GeneratedSecret`, which is not a Secret: it appears in `kubectl get generatedsecret -o
  yaml`, in Helm release values and in your git repository. Put only
  non-confidential values (such as a user name) there.
- **Consumers.** What an application does with the value, and rotating it
  everywhere it was copied, is up to the application.

## RBAC

The chart grants exactly the following, and nothing more:

| API group | Resource | Verbs | Why |
|---|---|---|---|
| `generatedsecrets.jabbas.eu` | `generatedsecrets` | `get`, `list`, `watch` | Read the specs. |
| `generatedsecrets.jabbas.eu` | `generatedsecrets/status` | `get`, `patch`, `update` | Write conditions and times. |
| `generatedsecrets.jabbas.eu` | `generatedsecrets/finalizers` | `update` | Needed on clusters with the `OwnerReferencesPermissionEnforcement` admission plugin (for example OpenShift) to set `blockOwnerDeletion` on the owner reference. |
| `""` | `secrets` | `get`, `list`, `watch`, `create`, `patch`, `update` | Read and write the generated Secrets. **No `delete`.** |
| `events.k8s.io` | `events` | `create`, `patch` | Publish Events. |
| `coordination.k8s.io` | `leases` | `get`, `update` (only the operator's own Lease, by `resourceNames`) | Leader election; a `Role` in the release namespace only. |
| `coordination.k8s.io` | `leases` | `create` | Creates the Lease on first start. Kubernetes RBAC cannot restrict `create` by name, so this is a separate rule. |

- **Cluster mode** (`watchNamespaces: []`): a `ClusterRole` and
  `ClusterRoleBinding`, so the permissions above apply in every namespace —
  including `get`/`list`/`watch` on all Secrets, because Kubernetes RBAC cannot
  be scoped by label.
- **Namespace mode** (`watchNamespaces: [a, b]`): a `Role` and `RoleBinding` in
  each listed namespace and no cluster-wide permission. This is a real boundary:
  the operator cannot see anything elsewhere. Choose it when a cluster-wide
  Secret reader is not acceptable. See
  [Installation](installation.md#scope-cluster-mode-and-namespace-mode).
- The operator cannot delete a Secret. Cleaning up after a `GeneratedSecret` is done
  by Kubernetes garbage collection (`Delete`) or not at all (`Retain`), and
  there are no finalizers.
- There are **no admission webhooks**, no cluster-scoped write permission, and no
  access to nodes, pods or ServiceAccounts.

The pod complies with the Pod Security Standard `restricted`: non-root,
read-only root file system, all capabilities dropped, no privilege escalation,
seccomp `RuntimeDefault`. The image is built `FROM scratch`: it contains the
static operator binary and `/licenses/`, nothing else. There is no operating
system layer, no shell, no package manager and no shared OS libc (musl is
statically linked into the binary), so there is nothing to patch besides the
binary itself and nothing a vulnerability scanner can match other than its Rust
crates. The image has no system CA bundle: the operator trusts the API server
through the ServiceAccount CA mounted into the pod, which is how the chart runs
it. Running the image against a cluster whose kubeconfig has no explicit CA is
not supported, because the kube client would then look for system roots that
are not there. (Images of 0.1.0 and 0.1.1 are built on distroless
`static-debian12:nonroot`, whose upstream stopped publishing updates in August
2026.)

## What is cached

- **Secrets: metadata only.** The operator watches Secrets through the
  metadata-only API and restricts the watch on the server with the label selector
  `app.kubernetes.io/managed-by=generated-secrets-operator`. Secret *data* never enters
  the watch cache, and unmanaged Secrets are not even listed.
- **Secret data is read only during a reconcile.** To plan a reconcile the
  operator reads the **one** Secret that has the `GeneratedSecret`'s name with a
  direct `GET` (also when it turns out not to be managed, in which case it is only
  inspected for ownership and then left alone), keeps it in memory for the
  duration of that reconcile, and drops it. Values are held in a type that is zeroed on drop and redacts itself when
  formatted.
- **`GeneratedSecret`s are cached in full.** They contain definitions, not generated
  values.

## Value redaction guarantees

Generated values never appear in:

- **Logs.** Values are wrapped in a type whose `Debug` and `Display` print
  `<redacted>`. The Kubernetes client library's own logging, which can print
  response bodies, is forced off whatever `LOG_LEVEL` says
  ([details](operations.md#logging)), and Kubernetes errors are logged as HTTP
  code and reason only. An end-to-end test applies every example, runs the
  operator at `debug` level and fails if any generated value (raw or
  base64-encoded) shows up in its logs.
- **Events and status.** Messages name keys, never values.
- **Metrics.** Only counts, durations and the next rotation time.
- **Error messages.** `ApplyFailed` carries the HTTP code and reason, not the
  API server's message (which can echo submitted data); `GenerationFailed`
  carries a cause that contains no key material.
- **Annotations.** The fingerprints annotation is visible to anyone who can read
  the Secret's *metadata*, including people who cannot read its data. Fingerprints
  are hashes of the generation *parameters*, not of values. The one value-related
  fingerprint, the htpasswd slot, is an HMAC keyed with the stored htpasswd line,
  so it cannot be used to test password guesses without access to the Secret
  data (see [Fingerprint format](fingerprints.md)).

The only place a value is written is the Secret itself.

## Adoption

When a `GeneratedSecret` is created and a Secret with its name already exists,
the operator **adopts** it only if the Secret carries the operator's labels
(`app.kubernetes.io/managed-by: generated-secrets-operator` and a
`generatedsecrets.jabbas.eu/owner-name` equal to the `GeneratedSecret`'s name)
and has no live controller owner. It then keeps every value whose stored
fingerprint matches, regenerates the rest, sets the owner reference according to
`deletionPolicy`, records the new `generatedsecrets.jabbas.eu/owner-uid` and
emits an `Adopted` Event. This is how a `Retain`ed credential survives an
uninstall and a reinstall. A Secret that is still owned by a *deleted*
`GeneratedSecret` is not adopted until garbage collection has removed that owner
(`WaitingForGarbageCollection`).

Adoption is decided by labels. Anyone who can create Secrets in a namespace could
craft a Secret with those labels and have a later `GeneratedSecret` of that name adopt
it (and, if its fingerprints do not match, overwrite its values). They already
have write access to Secrets in that namespace, so this is **not a privilege
escalation**; it is the reason for the guidance to treat write access to Secrets
as sensitive. A Secret *without* the labels is never adopted.

## Dependency advisories: the ignores

`cargo audit` and `cargo deny` run in CI. Four advisories are deliberately
ignored. The first is `RUSTSEC-2023-0071`, a timing side channel in RSA
private-key *operations* (the "Marvin attack") for which the `rsa` crate has no
patched release. The
operator uses RSA only to **generate** SSH keys (through the `ssh-key` crate,
`sshKeyPair.algorithm: rsa`); it never signs, decrypts or otherwise performs a
private-key operation with an RSA key, so the leaking operation is never
executed. The rationale is recorded next to the ignore in `.cargo/audit.toml` and
`deny.toml`, and is revisited when a fixed release exists.

A second advisory is ignored the same way: `RUSTSEC-2026-0387`, timing
variability in `crypto-bigint` operations that are meant to be constant-time.
The operator has `crypto-bigint 0.5.5` through `ssh-key 0.6` →
`elliptic-curve 0.13` → `p256`/`p384`/`p521`, and uses it only to **generate**
SSH ECDSA key pairs (`sshKeyPair.algorithm: ecdsa`); ed25519 (the default), RSA
and bcrypt do not use it. What is exposed is the subtraction-based `ct_lt`
range check, and the byte conversions, on the freshly sampled secret scalar
during key generation. The operator never signs, performs ECDH or decrypts with
such a key; besides sampling, only the public key is computed from the secret
scalar. Exploiting this needs a co-resident microarchitectural timing observer
while the key is generated. No fixed 0.5.x release exists; the fix is in
`crypto-bigint` 0.7.6 or later, and the ignore is revisited when a stable
`ssh-key` 0.7 ships. If you generate ECDSA keys and consider such an observer
part of your threat model, use ed25519 (the default) instead.

A third advisory is ignored for a different reason: `RUSTSEC-2026-0543` says
that `chrono` is **unmaintained** (all versions are affected, there is no patched
release, and its maintainer recommends `jiff`). It is informational; no
vulnerability is reported. The operator has `chrono` only as a **dev-dependency**:
the `cel` feature of `kube`, enabled for `generated-secrets-api`, pulls
`kube-core` → `kube-cel` → `cel` → `chrono` (`kube-cel` also depends on `chrono`
directly), and the tests use it to evaluate the CRD's CEL rules client-side. The
operator binary does not contain it (its normal and build dependency graph has no
`kube-cel`), so nothing running in your cluster is affected. Nothing in this
repository can drop it short of dropping the CEL tests: the `cel` feature of
`kube-core` enables the `validation` feature of `kube-cel`, which brings in
`chrono`, and `kube-cel` takes `cel` with its default features, which include
`chrono` as well. The ignore is removed when
`kube-cel` (or `cel`) drops `chrono`; it is tracked in
[#48](https://github.com/jabbas/generated-secrets-operator/issues/48).

A fourth advisory is ignored because the vulnerable code is not compiled in:
`RUSTSEC-2026-0620`, an arithmetic bug in the AVX-512 (IFMA) backend of
`curve25519-dalek` that can make scalar multiplication on an attacker-chosen
point return a wrong result (x86_64 only; the `serial`, `fiat` and AVX2
backends are not affected). Only `curve25519-dalek` 5.1.0 or later is patched.
The operator has 4.1.3 through `ssh-key 0.6` → `ed25519-dalek 2.2`, which
requires `curve25519-dalek ^4`, and uses it to **generate** SSH ed25519 key pairs
(the default algorithm). In 4.1.3 the AVX-512 backend exists only under
`cfg(nightly)`, which the crate's `build.rs` sets only when `rustc` reports the
nightly channel. The operator is built with stable Rust and with no `RUSTFLAGS`,
`--cfg` or target-feature/target-cpu setting that selects a `curve25519-dalek`
backend (the CI action `setup-rust-toolchain` only adds `-D warnings`), so the
`x86_64-unknown-linux-musl` binary uses the AVX2 backend and the
`aarch64-unknown-linux-musl` binary the serial backend; the affected code is not
in any released binary. The ignore is removed once `Cargo.lock` resolves
`curve25519-dalek` 5.1.0 or later (for example through a stable `ssh-key` 0.7
with `ed25519-dalek` 3), which `cargo tree -i curve25519-dalek` shows; it is
tracked in [#64](https://github.com/jabbas/generated-secrets-operator/issues/64).

## Release signing and SBOM

Every release (`X.Y.Z` and `X.Y.Z-rc.N`, plain semver tags without a `v`
prefix) is built by the GitHub Actions workflow `.github/workflows/release.yml`,
which:

- requires that the tagged commit is on `main`, matches the workspace version
  and has passed the full CI gate (tests, lints, `cargo deny`, `cargo audit`) as
  a push to `main`; the workflow does not run the test suite again, and it
  checks the RUSTSEC advisories again at release time;
- builds the static binaries and the multi-arch image (`linux/amd64`,
  `linux/arm64`) and packages the chart. A release candidate is built; a
  final release **promotes the image of its release candidate** instead (see
  below);
- scans the pushed image with [grype](https://github.com/anchore/grype) and
  fails the release on any **fixable** vulnerability of severity high or
  critical (vulnerabilities for which no fixed version exists yet are ignored,
  so a release is not blocked by something nobody can fix);
- signs the image (the multi-arch index and each platform image) and the chart
  with **cosign keyless signing** — there is no long-lived key; the signing
  certificate is issued to the workflow run through GitHub OIDC and recorded in
  the public Sigstore transparency log;
- generates an **SBOM** (SPDX JSON, with [syft](https://github.com/anchore/syft))
  of each platform image and attaches it to that platform image as a signed
  attestation;
- starts the pushed image on both architectures (`--help`) before the chart and
  the GitHub Release are published (for a release candidate; a promoted image
  is the digest that was started in the candidate's run).

**What the SBOM and the scan cover.** The operator binary is built with
[cargo-auditable](https://github.com/rust-secure-code/cargo-auditable), which
embeds the exact list of Rust crates (from `Cargo.lock`) in the binary; the
embedded list survives stripping. It inventories Cargo packages only, not C
components statically linked into the binary (such as musl or C code built by
a `-sys` crate). syft and grype read it, so for each platform image:

- the **SBOM** lists the Rust crates compiled into the operator (name, version,
  `pkg:cargo/…` purl) and nothing else: the image is `FROM scratch`, so there
  is no OS layer and no OS packages (the SBOMs of 0.1.0 and 0.1.1 also list the
  Debian packages of their distroless base). The release fails if an SBOM
  lists fewer than 100 Rust crates. It does not contain
  licence texts (those are in the image, see below), and it does not describe
  the chart or the Helm values;
- the **vulnerability scan** (grype) checks the same set, the binary's crates,
  against its vulnerability database at the time of the release. It does not
  check the
  chart, the Kubernetes version or your cluster, and it cannot see anything the
  database does not know yet. The release re-checks the RUSTSEC advisories of
  `Cargo.lock` with `cargo audit` and `cargo deny check advisories`; licences
  and sources are checked by `cargo deny` in CI for the same commit. The
  accepted advisories are explained above.

**Licence texts.** The image ships `/licenses/`: this project's `LICENSE` and
`NOTICE`, `THIRD-PARTY-LICENSES.txt` (every third-party crate of the operator's
normal dependency tree, with version and SPDX licence expression) and
`third-party/<crate>-<version>/` with each crate's licence files, so the MIT
and Apache-2.0 notice requirements of the bundled crates are met by the
artifact itself. The release build fails if a crate's licence files do not
cover its declared licence. The five `kube` crates publish no licence file;
for them the bundle holds the canonical Apache-2.0 text with a note saying it
was generated. Read the files without a shell (the image has none), for
example with
`podman create --name x <image> && podman cp x:/licenses ./licenses && podman rm x`.

The SBOM is a statement about a build, not a promise: a vulnerability published
after the release is not reflected in it. Re-scan the SBOM or the image with
your own tool to learn about newer advisories.

The GitHub Release carries the chart package, the two SBOMs
(`generated-secrets-operator-<tag>-linux-amd64.spdx.json` and `…-linux-arm64.spdx.json`)
and a `SHA256SUMS` file. The SBOM files there are copies; the signed
attestations in the registry are the authoritative ones, and `SHA256SUMS`
protects only the download, it is not signed itself.

The signatures and attestations are created with cosign v2, in the legacy
(OCI tag based) format. cosign v2 and v3 can verify them with the commands
below.

A valid signature proves that the artifact was produced by that workflow of the
`jabbas/generated-secrets-operator` repository for exactly that tag. The identity to
check is:

| Property | Value |
|---|---|
| Certificate identity | `https://github.com/jabbas/generated-secrets-operator/.github/workflows/release.yml@refs/tags/<tag>` |
| OIDC issuer | `https://token.actions.githubusercontent.com` |

> **Renamed in 0.2.0:** releases up to `0.1.5` were published as
> `secretspec-operator` (image, charts, release assets and signing identity under
> that name); verify those with the old names. Everything on this page uses the
> new names.

> **Legacy tag:** `0.1.0` was released under the tag `v0.1.0` (image
> `:v0.1.0`, signing identity `refs/tags/v0.1.0`). Later releases use plain
> semver tags.

**What the signature of a final release attests.** A final release `X.Y.Z` does
not rebuild the image: it publishes the image of the release candidate
`X.Y.Z-rc.N` that was tagged on the same commit and tried out
([ADR 0005](adr/0005-promote-release-candidates.md)). Before it signs, the
workflow verifies the candidate's own signature (the bytes were built by this
workflow at the tag `X.Y.Z-rc.N`), checks the platforms and the image labels
(the revision is the tagged commit, the version is `X.Y.Z`), scans the image
again with the current vulnerability database, and generates the SBOMs again.
It then signs and attests **the same digest** with the identity of the final
tag. So a valid signature of `…@refs/tags/X.Y.Z` on a promoted image means: this
workflow, at this tag, checked that digest and published it. The digest is
the one built at the candidate tag.

Both identities verify against a promoted image, for the final tag and for the
candidate tag (`cosign verify` with either `…@refs/tags/X.Y.Z` or
`…@refs/tags/X.Y.Z-rc.N`); the image has two signatures and its platform images
have two SBOM attestations. The documented commands use the final tag. The
chart is packaged again at the final version, and the workflow asserts that it
equals the candidate's chart except for `version` and `appVersion`. A final
release published with an explicit `rebuild:` line in its tag message (an
emergency, no candidate) is built like a candidate and only has the final
identity; its release notes say so.

The image label `org.opencontainers.image.version` is the base version `X.Y.Z`,
also on a release candidate (`revision` is the commit); releases up to 0.1.3
label a candidate with its own tag.

Set the variables for the release you are installing. For the current release,
`0.2.1`:

```sh
TAG=0.2.1                  # the git/image tag (plain semver)
CHART_VERSION=0.2.1        # the chart version
IDENTITY="https://github.com/jabbas/generated-secrets-operator/.github/workflows/release.yml@refs/tags/${TAG}"
ISSUER="https://token.actions.githubusercontent.com"
```

From 0.1.1 on, `<tag>` is the plain version and equals the chart version
(`0.2.1-rc.1` for a release candidate). For the legacy `0.1.0` use
`TAG=v0.1.0` and `CHART_VERSION=0.1.0`.

Verify the image (the tag resolves to the multi-arch index, which is signed):

```sh
cosign verify "ghcr.io/jabbas/generated-secrets-operator:${TAG}" \
  --certificate-identity "${IDENTITY}" \
  --certificate-oidc-issuer "${ISSUER}"
```

Verify the chart:

```sh
cosign verify "ghcr.io/jabbas/charts/generated-secrets-operator:${CHART_VERSION}" \
  --certificate-identity "${IDENTITY}" \
  --certificate-oidc-issuer "${ISSUER}"
```

The SBOM attestation is attached to each **platform** image, not to the
multi-arch index, because an SBOM describes the contents of one platform. Look up
the digest of the platform you run (`amd64` or `arm64`) in the index, then verify
the attestation of that digest:

```sh
ARCH=amd64   # or arm64

# With Docker:
PLATFORM_DIGEST="$(docker buildx imagetools inspect "ghcr.io/jabbas/generated-secrets-operator:${TAG}" --raw \
  | jq -r --arg arch "${ARCH}" '.manifests[] | select(.platform.os == "linux" and .platform.architecture == $arch) | .digest')"

# Without Docker, use crane instead (run one of the two commands, not both):
# PLATFORM_DIGEST="$(crane digest "ghcr.io/jabbas/generated-secrets-operator:${TAG}" --platform "linux/${ARCH}")"

cosign verify-attestation "ghcr.io/jabbas/generated-secrets-operator@${PLATFORM_DIGEST}" \
  --type spdxjson \
  --certificate-identity "${IDENTITY}" \
  --certificate-oidc-issuer "${ISSUER}"
```

The attestation output is a stream of signed
envelopes whose `payload` is the base64-encoded in-toto statement; to read the
SBOM itself:

```sh
cosign verify-attestation "ghcr.io/jabbas/generated-secrets-operator@${PLATFORM_DIGEST}" \
  --type spdxjson \
  --certificate-identity "${IDENTITY}" \
  --certificate-oidc-issuer "${ISSUER}" \
  | jq -r '.payload | @base64d | fromjson | .predicate'
```

Tags are mutable in principle. For the strongest guarantee, take the digest
printed by `cosign verify` (`critical.image.docker-manifest-digest`, the index
digest) and install with `image.digest`
([Installation](installation.md#registry-mirror-pull-secrets-and-digest-pinning)).
Only version tags are published; there is no `latest`.

### The HTTP Helm repository

The chart is also listed in a classic HTTP Helm repository,
`https://jabbas.github.io/helm-charts` (GitHub Pages of
[`jabbas/helm-charts`](https://github.com/jabbas/helm-charts)). It is a
convenience channel with a **weaker trust model** than the OCI chart:

- **Nothing on it is signed**, and neither Helm nor Flux verifies a signature
  for an HTTP repository. `helm install` trusts the `index.yaml` it fetches and
  the package behind the URL in it, and does not check the index digest.
- **The index holds no packages.** Every entry points at the chart package
  attached to the GitHub Release of this repository
  (`…/releases/download/<tag>/generated-secrets-operator-<version>.tgz`) and carries
  its SHA-256. Anyone who can write to `jabbas/helm-charts` (or the Pages site)
  can point a version at a different package; the only credential that can do so
  automatically is a fine-grained token limited to that repository, held in the
  `helm-charts` Environment of this repository and available only to release
  tags.
- **The package is the signed chart.** It is byte-identical to the chart layer
  of the OCI chart of the same version, whose manifest is cosign-signed. The
  release workflow asserts that the package's SHA-256 equals that layer digest
  and the `SHA256SUMS` entry before it adds the version to the index, and never
  changes an entry that exists. The package itself carries no separate
  signature (`SHA256SUMS` is not signed either).

You verify the channel by chaining the digests: `cosign verify` the OCI chart,
read the digest of its chart layer, and compare it with the SHA-256 of the
downloaded package and with the `digest` in `index.yaml`. The exact commands,
including for `0.1.0` with its legacy `v0.1.0` identity, are in
[Installation: What is and is not verified](installation.md#what-is-and-is-not-verified).
For automated installs that must be checked, use the OCI channel (Flux:
`OCIRepository` with `verify`, same page).

## Reporting a vulnerability

Please report suspected vulnerabilities **privately** through GitHub private
vulnerability reporting: open
<https://github.com/jabbas/generated-secrets-operator/security/advisories/new>. Do not
open a public issue or pull request for a security problem. Include the version,
a description and, if possible, a way to reproduce it; never include real
secrets.
