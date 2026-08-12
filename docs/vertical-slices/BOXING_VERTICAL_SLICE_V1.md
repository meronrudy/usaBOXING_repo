# BOXING_VERTICAL_SLICE_V1

## Buyer And Decision

Primary ICP: elite performance departments and institutional sports-performance programs.

Canonical decision:

```text
What should change in this athlete's next training block, based on bounded, inspectable evidence?
```

## Workflow

```text
Athlete
  -> Session configuration
  -> Instrument preflight
  -> Apple capture
  -> SessionBundle
  -> Validation
  -> Synchronization
  -> QA
  -> Events / segments
  -> Features
  -> Evaluation
  -> Assessment
  -> Training-block recommendation
  -> Portable report
```

## Inputs

- One athlete identifier and actor record.
- One boxing session configuration.
- iPhone video asset with capture metadata.
- Apple Watch heart-rate stream with timestamps.
- Optional HealthKit context observations.
- Manual event annotations for initial ground truth.
- Timing anchors linking host, Watch, and video clocks.

## Outputs

- Validated SessionBundle.
- Ingest receipt.
- Synchronization estimate and provenance.
- QA summary.
- Boxing events and segments.
- Deterministic feature records.
- Evaluation summary.
- Training-block assessment.
- Portable report with evidence links and limitations.

## Expected Instruments

- iPhone camera as video source.
- Apple Watch as heart-rate source.
- HealthKit as contextual observation source.
- Manual annotation source for event truth.

## Required Streams

- Video stream metadata and asset reference.
- Heart-rate stream when Watch capture is available.
- Timing anchor stream.
- Manual annotation stream for v1 event labels.

Missing heart-rate data does not invalidate the whole session. It creates explicit QA and confidence limits.

## Event Types

- Jab
- Cross
- Hook
- Uppercut
- CombinationStart
- CombinationEnd
- ExchangeStart
- ExchangeEnd
- RoundStart
- RoundEnd
- ManualMarker

Manual annotation is valid ground truth. Automated punch classification is unsupported in v1.

## Segment Types

- Round
- Rest
- Exchange
- HighOutputInterval

## Deterministic Features

- Punches per minute.
- Events per minute.
- Combination density.
- Within-round output decay.
- Round-to-round decay.
- Recovery duration.
- Burst frequency.
- Round variability.
- Pacing consistency.
- Left/right event distribution.
- Left/right asymmetry where measurement supports it.

Every feature includes `feature_id`, `feature_version`, `actor_id`, `interval`, `value`, `unit`, `confidence`, `provenance`, and `input_refs`.

## QA Requirements

The system must produce explicit flags for:

- time non-monotonicity;
- low confidence;
- missing data;
- rate mismatch;
- drift out of bounds;
- calibration unknown;
- stream truncation;
- occlusion.

The system must not silently repair inputs or upgrade weak evidence into confident output.

## Report Fields

- Finding.
- Evidence.
- Confidence.
- Relevant sessions.
- Observed change.
- Interpretation.
- Recommended intervention.
- Limits and unsupported inferences.
- Source references.
- Algorithm and schema versions.

## Evidence Boundaries

The vertical slice enforces:

```text
SOURCE OBSERVATION
  -> MEASUREMENT
  -> FEATURE
  -> INFERENCE
  -> RECOMMENDATION
```

No stage may silently become another.

## Unsupported Claims

V1 does not claim:

- automated punch-classification accuracy;
- medical diagnosis or treatment;
- validated injury prediction;
- universal sport coverage;
- production hosted multi-tenancy;
- high-scale cloud processing;
- consumer gym optimization.
