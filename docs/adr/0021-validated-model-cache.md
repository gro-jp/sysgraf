# 0021 — Cache validated whole-workspace models

Status: accepted. Date: 2026-12-11.

## Context

Repeated reads recompile unchanged KCL, adding seconds to large local workspaces. A cache must not hide external edits, invalid source, or project boundaries.

## Decision

Cache only successfully compiled and semantically validated models, keyed by project, configured worker and the full source revision. Reload source before every lookup. Share initialization for retained keys, bound retention with a small LRU and per-result byte budget, and retry failures/cancellation. Keep the cache in process and return independent values.

Evaluation must remain a pure projection. Restrict serialization imports to named pure functions before evaluation; JSON/YAML file writers are outside the existing model contract. Do not allow whole serialization module values to escape the check.

## Alternatives and consequences

Persisting compiled projections would require compiler/version migration and disk-cache lifecycle management. Incremental compilation could reduce first-load cost but requires a correct dependency index. This first cache reduces unchanged-read latency while preserving complete validation on changed source. It does not improve cold compilation, indexing or browser rendering. Full source hashing, result cloning and JSON response serialization still cost time. Conservative serialization alias checks can reject shadowed names; descriptive aliases avoid that ambiguity.
