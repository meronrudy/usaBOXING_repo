# ADR 0003: Greenfield Apple Migration

## Status

Accepted

## Context

`GREENFIELD/apple` proves useful host-side patterns: HealthKit acquisition, WatchConnectivity, live Watch workout capture, Swift/Rust ABI calls, shared state, and iPhone/Watch/Mac surfaces. Its Peakmodoro domain model is not the canonical SportCore model.

## Decision

Preserve the Apple-native infrastructure patterns and replace Peakmodoro domain ownership with SportCore contracts. Production Apple work moves to `hosts/apple/` with `SportCoreApple`, `USABoxingiPhone`, `USABoxingWatch`, and `SportCoreStudio`. Peakmodoro-specific Rust and Swift domain logic is archived under `experiments/peakmodoro/` after a reproducible baseline is preserved.

Swift owns host concerns: HealthKit, AVFoundation, WatchConnectivity, permissions, lifecycle, filesystem access, UI, local caches, and presentation. Rust owns SportCore truth: identity, instruments, units, timing, synchronization, QA, events, segments, features, validation, provenance, confidence, reports, evaluations, and sport rules.

## Consequences

Apple apps become one evidence system instead of three independent product prototypes. Swift may observe facts, transport state, and present results, but it must not invent SportCore facts.
