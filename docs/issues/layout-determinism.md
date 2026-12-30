# Layouts that differ between renders of the same source

Found while reviewing PR #82: comparing master against the PR on random graphs, some inputs with subgraphs produced a different diagram on each run. For some inputs one of the arrangements is also wrong: two nodes overlap (one input showed that arrangement in 23 of 40 runs). Three causes, all the same kind: a layout decision that depends on `HashMap`/`HashSet` iteration order, which Rust seeds differently for every map. All three are fixed; the third by upgrading `ascii-dag` to 0.11.0.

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

## Causes

1. **Native backend, long edges** (`layout/layered.rs`, `augment_long_edges`). The stand-in nodes for long edges were returned in a `HashSet` and appended to their layers in iteration order. That order breaks barycenter ties. **Fixed:** they are returned in creation order.
2. **Native backend, subgraph whose direction is perpendicular to its parent's** (`layout/layered.rs`, `order_buckets_inner`). The topological sort of the members started from a queue filled by iterating a `HashMap`. **Fixed:** both backends now call one sort, `layout::subgraph::topo_sort_acyclic_members`, which seeds its queue in member order and ignores self-edges. The Sugiyama post-pass that promotes `__end__` markers also takes them in declaration order now, not in the library's node order.
3. **Default backend, a subgraph block tied with another block in a layer** (`ascii-dag` 0.9.1, `algorithms/sugiyama/subgraph.rs`). Each layer is partitioned into per-subgraph blocks held in a `HashMap`, the blocks are sorted by average position, and blocks with equal averages keep hash order. **Fixed** by the upgrade to 0.11.0, see below.

## The upgrade to `ascii-dag` 0.11.0

`ascii-dag` fixed cause 3 in 0.10.1. A `[patch]` of 0.9.1 was not an option (patches do not reach users of a published crate), and 0.10 changed layouts broadly, so the upgrade came with corrections.

**API.** `add_node_with_size` became `add_node(id, CustomNode { painter: None, .. })`, and `NodeKind` is read from `ascii_dag::ir`. `level_spacing`/`node_spacing` are honoured since 0.10, so they are pinned to the values 0.9 hardcoded (0 and 3); our own gaps stay in step 4.5 of `sugiyama_layout`.

**Corrections**, in `layout/sugiyama/corrections.rs`:

| Change in the library | What it did to us | Correction |
|---|---|---|
| Label and routing rows are budgeted per level, not for the whole graph | 81 snapshot files differed, mostly by a column or two | `level_offsets` computes the flow-axis start of every level as 0.9 did; the library's flow coordinate is not used |
| Blocks and loose nodes are compacted to the leading edge | Chains leaving a subgraph became staircases | `align_loose_nodes` lines lone outside nodes up with their neighbours, outwards from subgraph members |
| Same | A subgraph below another was no longer centred under it | `align_entered_subgraphs` shifts a block that edges only enter, when nothing else is level with it and it is not already under its sources |

Without the first correction every diagram with a label or a long edge moves. It is a copy of library logic that we now own.

### Layouts that still differ (17 snapshot files, all with subgraphs)

Classes: A better, B equivalent, C worse (one, mild: Subgraphs TB).

| Diagram (files) | Class | Difference |
|---|---|---|
| Perpendicular subgraph (unit, snapshot, corpus x2) | A | 0.9.1 drew box `A` over the subgraph title; `A --> Sub` now sits below the block |
| Supervisor (unit, 2 snapshots, corpus x2) | B | The `beat` edge leaves `Worker` straight, one row higher |
| Edge crosses subgraph (snapshot, corpus x2) | B | One column narrower between `Services` and `Infra` |
| Wrapped edge label (snapshot, corpus x2) | B | Two fewer blank rows between the two parts |
| Subgraphs TB (corpus x2) | C, mild | The diagram is flush left (39 columns, was 47) and `Backend` is centred under its two sources, but `SW --> API` now takes two bends and enters the block through its side wall, with a `┼` on the border. See "A router tie" below |

Two assertion tests needed their lookup tightened, with the same bound:

- `edges_are_spatially_routed_not_text_summary` compared glyph counts with a render of the same diagram without the edge, which 0.9.1 drew with `Alpha` and `Beta` overlapping. It now requires the edge in every row between the two boxes. The render with the edge is unchanged.
- `subgraph_bottom_border_has_at_most_one_junction_glyph` skipped the border row because an edge label now shares it, outside the box.

### A router tie that the new positions exposed (not fixed here)

The side-wall entry in `subgraphs_tb` is the router's doing, not the layout's. The path search (`Grid::route_edge_with_inner_cost`) keeps one cost per cell and starts every horizontal-first route facing Right, so a first move to the Left pays a corner. At the cell above the target that ties the one-bend route with the two-bend detour, and whichever is found first wins. On 0.9.1's positions the same tie happened to fall the other way.

Tried and reverted: starting a horizontal-first route facing its target's side. It fixes `subgraphs_tb` and makes five more fixtures symmetric (`diamond_branches`, `fork_in_tb`, `back_edge_td_cycle`, `multiline_label`, `b7_tb_sibling_subgraph`), but it is a router change far wider than this upgrade: of 2,000 random flowcharts without subgraphs, 947 render differently (61 without it), and `┼` glyphs go from 2,900 to 2,971 (219 diagrams with more, 152 with fewer); with subgraphs, from 7,647 to 7,779. The same rule for vertical-first routes also cost a crossing in `edge_crosses_subgraph_boundary` (8 to 9). A fix belongs in a router change with its own ceiling, where the search keeps a cost per cell and direction.

### Tried and rejected: the library's own level spacing

Dropping `level_offsets` and using the library's flow coordinate would remove about 100 lines. Measured: 69 snapshot files change, and most diagrams get 2 to 8 columns narrower, because unlabelled levels in a diagram with labels shrink from 6 columns to 4. Rejected because that gap is what the horizontal arrow tails of PR #82 turn in: with it, #82's `compact_fan_in_keeps_arrow_strokes_and_long_label_clear_of_its_line` fails (4 arrows with a stroke, 5 expected) and so does its crossing-guard test. The roadmap entry "Sugiyama sub-phase 4b" stays open for doing this deliberately, with the gaps retuned.

This branch and PR #82's head (`e467e0c`) were merged locally: 1,235 crate tests pass and no snapshot is pending, so the two can merge in either order.

### Measured on random graphs

2,000 flowcharts each, 4 to 8 nodes, 0.9.1 (`bd9c936`) against this change. "Overlap" and "inside" are computed from node rectangles.

| | 0.9.1 | 0.11.0 |
|---|---|---|
| Without subgraphs: identical renders | | 1,939 of 2,000 |
| With subgraphs: identical renders | | 156 of 2,000 |
| With subgraphs: node on top of another node | 78 | 0 |
| With subgraphs: outside node within a subgraph's members' bounds | 937 | 562 |
| With subgraphs: total `┼` glyphs | 6,848 | 7,647 |
| With subgraphs: total columns | 72,656 | 72,189 |
| With subgraphs: total rows | 52,400 | 52,586 |

0.9.1 figures vary a little between runs because its output does.

**The overlap noted at the top** is gone: the minimal tie (`SUBGRAPH_BLOCK_TIED_WITH_A_NODE`) rendered 2 ways in 40 runs on 0.9.1 and 1 way now, without overlap either time; three random inputs that overlapped in 18 to 40 of 40 runs on 0.9.1 overlap in none now.

### Still imperfect

- **More crossings in dense subgraph diagrams.** 728 of 2,000 have more `┼` glyphs than before and 502 have fewer. This comes from the library's placement: without the two alignment passes the total is higher still (7,870).
- **Outside nodes inside a subgraph's bounds.** Most come from the library. The alignment passes add 24 cases and remove 13: they never move a node into a block themselves, but the older `smooth_singleton_layers` has no subgraph guard and reads the moved positions. Guarding it is the next thing to try.
