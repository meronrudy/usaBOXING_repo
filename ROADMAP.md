# usaBOXING Venture-Scale Execution Program

## Program

Use one GitHub program: `usaBOXING Venture-Scale Execution`.

Critical path:

```text
M0 Repository Control
  -> M1 Boxing Vertical Slice Contract
  -> M2 Deterministic Boxing Execution
  -> M3 Apple Capture Stack
  -> M4 Reproducibility & Evaluation
  -> M5 Scientific Validation
  -> M6 Coach Product
  -> M8 Rowing Portability Proof
  -> M11 Commercial Validation
  -> M12 Sports-Tech Capital Readiness
```

`M7`, `M9`, and `M10` may proceed in parallel only after M3 and M4 stabilize.

## Milestones

### M0 - Repository Control

Objective: establish engineering trust before adding functionality.

Gate:

- clean checkout;
- `cargo fmt --check` green;
- `cargo test --workspace` green;
- Clippy green;
- no tracked build products;
- CI required on `main`;
- roadmap represented by issues.

Nothing from M2 onward should merge until M0 is green.

### M1 - Boxing Vertical Slice Contract

Objective: freeze the buyer, product decision, evidence chain, and exact `BOXING_VERTICAL_SLICE_V1` workflow.

Gate: the workflow must be one executable boxing path, not broad platform language.

### M2 - Deterministic Boxing Execution

Objective: make the Rust and CLI path real from SessionBundle through report.

Gate: one fixture executes validation, sync, QA, features, evaluation, and report twice with byte-identical deterministic outputs where determinism is claimed.

### M3 - Apple Capture Stack

Objective: adapt `/GREENFIELD/apple` into the canonical SportCore Apple reference stack.

Gate: iPhone records video, Watch captures HR, a bundle assembles, Rust validates it, Mac opens it, CLI validates it, and results match.

### M4 - Reproducibility & Evaluation

Objective: expand fixtures, goldens, deterministic regression gates, and model execution contracts.

### M5 - Scientific Validation

Objective: quantify instrument, synchronization, annotation, feature, and protocol validity.

### M6 - Coach Product

Objective: produce a coach-facing training-block decision with evidence, confidence, limits, and provenance.

### M7 - Institutional Runtime

Objective: add hosted organization, RBAC, API, storage, and observability after local execution stabilizes.

### M8 - Rowing Portability Proof

Objective: prove SportCore is not BoxingCore by implementing rowing through extension surfaces only.

### M9 - SDK & Integration Ecosystem

Objective: create adapter interfaces, reference adapters, and conformance checks for external data sources.

### M10 - Governance & Security

Objective: make athlete data rights, consent, exports, audit, encryption, and incident response first-class.

### M11 - Commercial Validation

Objective: secure paid institutional pilots and measure deployment, usage, integration cost, renewal intent, and expansion intent.

### M12 - Sports-Tech Capital Readiness

Objective: demonstrate a real boxing session and rowing reuse in a 90-second diligence-ready story.

## Anti-Roadmap

Do not prioritize additional sport stubs, Kubernetes, microservices, consumer social features, leaderboards, generative coaching chat, automated punch-classification marketing, model marketplaces, broad integrations without an ICP use case, or high-scale cloud engineering before the relevant gates clear.
