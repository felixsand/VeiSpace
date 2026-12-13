# VeiSpace

*An open-source, offline-first collaboration engine built on Veilid.*

Engineering specification package | v0.3.1 | 2026-12-06

The approved v0.3.1 [local replica and qualification contract](docs/03-decisions.md#adr-052--local-replica-and-platform-qualification) applies to all SDKs. The [acceptance scenarios](tests/conformance-cases.md#v031-acceptance-scenarios) identify the evidence required before publication.

## Milestone 1 implementation

The local notes example uses the Rust engine through generated Flutter Rust
Bridge bindings. Build instructions, the tested platform matrix and remaining
gates are in [the milestone 1 engineering report](docs/12-foundation.md).
Use the [manual testing guide](docs/15-manual-testing.md) to exercise the local
Flutter Notes app. The [Flutter sharing acceptance matrix](docs/16-flutter-sharing-acceptance.md)
tracks mobile and Web sign-off for the full app.

**Specification status:** Architecture baseline approved. Protocol v1 and production security review remain open. VeiSpace is the approved project name. Architecture baseline v0.3 supersedes v0.2.0 on the revised policies and implementation preferences in [docs/11-revision-review.md](docs/11-revision-review.md).

## Mission

VeiSpace is a reusable, open-source, mobile-first Rust collaboration engine for local-first applications. Users can share tasks, notes, calendars and other application-defined data across their approved devices and collaborators without an application-operated server, account service or mandatory hosted relay. Veilid provides public-network discovery and asynchronous exchange; Loro provides CRDT semantics. Every authorized device maintains a full local replica of its live Spaces. Application-layer end-to-end cryptography and authorization are independent of network trust.

## Project naming

**VeiSpace** is the project and library brand. The name references Veilid and the shared Space abstraction, without restricting the library to any particular application. Use `VeiSpace` in prose and `veispace` as the proposed repository and package-name stem. Exact registry identifiers, ownership, availability and trademark compatibility remain to be verified before publication. VeiSpace is built on Veilid; the name does not imply official affiliation or endorsement.

## Reading order

| File | Purpose |
|---|---|
| [AGENTS.md](AGENTS.md) | Instructions and first implementation tasks for coding agents |
| [docs/01-requirements.md](docs/01-requirements.md) | Product scope, functional and non-functional requirements |
| [docs/02-architecture.md](docs/02-architecture.md) | Components, state, boundaries, workflows |
| [docs/03-decisions.md](docs/03-decisions.md) | ADR register: all 51 numbered decisions |
| [docs/04-protocol.md](docs/04-protocol.md) | Wire model, replication, discovery and conformance design |
| [docs/05-security.md](docs/05-security.md) | Threat model, key management, permissions, recovery |
| [docs/06-sdk.md](docs/06-sdk.md) | Flutter-first API and cross-platform mapping |
| [docs/11-revision-review.md](docs/11-revision-review.md) | Approved changes and remaining review recommendations |
| [docs/07-implementation.md](docs/07-implementation.md) | Repository plan, phased backlog, acceptance gates |
| [docs/08-testing.md](docs/08-testing.md) | Test matrix, invariants, release criteria |
| [docs/09-open-issues.md](docs/09-open-issues.md) | Explicit blocking design questions and risk register |
| [docs/10-references.md](docs/10-references.md) | Primary technical references |
| [protocol/draft.cddl](protocol/draft.cddl) | Illustrative CBOR structure; not a registered wire format |
| [tests/conformance-cases.md](tests/conformance-cases.md) | Executable-test backlog with deterministic scenarios |

## Status conventions

- **Approved:** user-agreed architectural policy (ADR numbers are stable).
- **Proposed:** engineering detail suggested to implement the policy; not independently approved or frozen.
- **Gate:** unresolved design or validation required before enabling a feature. Do not silently substitute an alternative.
- MUST, SHOULD and MAY describe intended library requirements; proposed wire details are not normative interoperability contracts until frozen.

The ADR register is the authority for product intent. Requirements elaborate it; detailed specs may not weaken it. If two decisions conflict, the later explicit decision takes precedence; raise unresolved contradictions as issues. No new architecture decision is implied by a provisional identifier, threshold, interface or work breakdown. Changes to agreed behavior require a new ADR.

## Non-negotiable boundaries

Offline editing is not the same as offline delivery. Public DHT persistence is best effort; absence of all replicas can make recovery impossible. Revocation is eventually enforced, not instantaneous. No on-device encryption layer beyond platform/Veilid protections is in scope. Initial application-layer cryptography uses Veilid-native classical services; PQ migration is deferred until supported and reviewed. Backups are intentionally unencrypted portable archives, potentially containing plaintext content and Space keys; users/applications must protect them externally. No automatic phrase-only network recovery. No production readiness claim until gates pass. Browser background execution, secure storage and network participation differ from native environments.

## Distribution intent

Software, bindings, reference apps, protocol schemas and conformance fixtures: MIT OR Apache-2.0. Specification and developer prose: CC BY 4.0. Actual dependency obligations must be reviewed before release; third-party components retain their own licenses.
