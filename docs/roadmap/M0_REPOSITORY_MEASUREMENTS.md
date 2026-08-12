# M0 Repository Measurements

Measured on 2026-08-12 from `/Volumes/128/usaBOXING_repo`.

## Cleanup Scope

The following tracked generated or workstation artifacts were removed from the
index for the next commit:

| Class | Count |
| --- | ---: |
| Rust `target/` artifacts | 5,842 |
| Swift `.build/` artifacts | 1,477 |
| Swift `.swiftpm/` artifacts | 3 |
| `.DS_Store` files | 16 |
| Total tracked deletions | 7,333 |

The canonical Python generator `generate_registries.py` was removed from the
working tree to align the repository with the zero-Python source-of-truth rule.

## Size Baseline

After removing local build products, repairing the local Git object store from
`origin`, and before history rewrite:

| Measurement | Size |
| --- | ---: |
| Working tree including `.git` | 393M |
| `.git` directory | 392M |
| Checkout payload, approximate | 1M |
| `GREENFIELD/` after Apple cache removal | 180K |

The largest tracked files after the cleanup are small source or registry files;
no large source-of-truth binary payload is currently required for the canonical
repository path.

## History Rewrite Decision

History rewrite is not part of M0 implementation by default. It should be
handled as a separate, explicit decision because it rewrites published history
and requires coordination with every clone and any open branches.

Recommended next issue:

1. Measure fresh clone size after this cleanup lands.
2. Measure `.git` size after normal garbage collection.
3. Identify historical blobs that still dominate repository transfer size.
4. Approve or reject `git filter-repo` based on quantified transfer savings
   and collaborator coordination cost.
