# Layouts that differ between renders of the same source

Found while reviewing PR #82: comparing master against the PR on random graphs, some inputs with subgraphs produced a different diagram on each run. For some inputs one of the arrangements is also wrong: two nodes overlap (one input showed that arrangement in 23 of 40 runs). Three causes, all the same kind: a layout decision that depends on `HashMap`/`HashSet` iteration order, which Rust seeds differently for every map.

## Evidence

`tests/layout_determinism.rs` renders one source 60 times in one process and requires a single distinct output. Before any fix:

| Input | Backend | Result |
|---|---|---|
| Two long edges out of one node, no subgraph | native (`--native`) | 2 outputs, two target nodes swap (24 and 16 of 40 runs of the binary, a separate probe) |
| Sideways subgraph with four members no edge orders | native | more than one output |
| Subgraph block tied with a free node in one layer | default (Sugiyama) | 2 outputs, 31 and 29 of 60 renders |

On 300 random graphs per family, counting inputs that rendered more than one way in 8 runs (master `9bb3c72`):

| Family | Default backend | Native, before | Native, after |
|---|---|---|---|
| No subgraph | 0 | 9 | 0 |
| One subgraph | 24 | 6 | 0 |

None of the 51 `.mmd` files in the repository varies on either backend, which is why no snapshot test was flaky.

Cause 3 reaches every diagram that registers subgraphs with the library: flowchart subgraphs, composite states and architecture groups. A second sample during review (default backend, 250 random inputs per family, 8 runs each):

| Family | Inputs that varied |
|---|---|
| Flowchart, one subgraph | 18 (7%) |
| Flowchart, two subgraphs | 24 (10%) |
| Flowchart, nested subgraphs | 22 (9%) |
| State diagram, one composite | 45 (18%) |
| State diagram, two composites | 72 (29%) |
| State diagram, nested composites | 34 (14%) |
| Flowchart or state diagram, no subgraph (500 inputs) | 0 |

Swapping that one `HashMap` for a `BTreeMap` in a scratch copy of the library took the same 2,000 inputs to 0, so cause 3 is the only source left on the default backend.

Workaround until the upgrade: `--native` / `LayoutBackend::Native` for flowcharts and state diagrams. Architecture diagrams always use the default backend and have none.

## Causes

1. **Native backend, long edges** (`layout/layered.rs`, `augment_long_edges`). The stand-in nodes for long edges were returned in a `HashSet` and appended to their layers in iteration order. That order breaks barycenter ties. **Fixed:** they are returned in creation order.
2. **Native backend, subgraph whose direction is perpendicular to its parent's** (`layout/layered.rs`, `order_buckets_inner`). The topological sort of the members started from a queue filled by iterating a `HashMap`. **Fixed:** both backends now call one sort, `layout::subgraph::topo_sort_acyclic_members`, which seeds its queue in member order and ignores self-edges. The Sugiyama post-pass that promotes `__end__` markers also takes them in declaration order now, not in the library's node order.
3. **Default backend, a subgraph block tied with another block in a layer** (`ascii-dag` 0.9.1, `algorithms/sugiyama/subgraph.rs`). Each layer is partitioned into per-subgraph blocks held in a `HashMap`, the blocks are sorted by average position, and blocks with equal averages keep hash order. **Not fixed here**, see below.

## Why cause 3 is not fixed in this change

`ascii-dag` fixed it in 0.10.1 ("Layout is deterministic across processes"). Tried against our suite:

| Attempt | Result |
|---|---|
| 0.9.1 without its `std` feature (it then uses ordered maps) | does not compile: the crate references `std::collections::HashSet` unconditionally |
| 0.10.0, 0.10.1, 0.10.3 | compile with a deprecation warning; 64 of 1,141 crate tests fail, because 0.10.0 changed layouts broadly |
| 0.11.0 | does not compile: `add_node_with_size` is removed and `NodeKind` moved |

A `[patch]` of 0.9.1 is not an option, because `mermaid-text` is published and patches do not reach its users. When upgrading, check the overlapping-node arrangement mentioned at the top: the upgrade makes the arrangement fixed, which is not the same as making it the right one.

So the fix for cause 3 is the upgrade itself: an API migration plus a review of every changed layout, which needs its own scope ceiling. Until then `default_layout_is_deterministic_around_a_subgraph` stays `#[ignore]`d with this file as its reason; remove the attribute when the dependency is at 0.10.1 or later.
