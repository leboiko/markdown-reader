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

Swapping that one `HashMap` for a `BTreeMap` in a scratch copy of the library took the same 2,000 inputs to 0, so cause 3 explains every one of those inputs. That is a statement about this sample, not a proof that the default backend has no other source; `tests/layout_determinism.rs` keeps a seeded random check on both backends for that reason.

## Causes

1. **Native backend, long edges** (`layout/layered.rs`, `augment_long_edges`). The stand-in nodes for long edges were returned in a `HashSet` and appended to their layers in iteration order. That order breaks barycenter ties. **Fixed:** they are returned in creation order.
2. **Native backend, subgraph whose direction is perpendicular to its parent's** (`layout/layered.rs`, `order_buckets_inner`). The topological sort of the members started from a queue filled by iterating a `HashMap`. **Fixed:** both backends now call one sort, `layout::subgraph::topo_sort_acyclic_members`, which seeds its queue in member order and ignores self-edges. The Sugiyama post-pass that promotes `__end__` markers also takes them in declaration order now, not in the library's node order.
3. **Default backend, a subgraph block tied with another block in a layer** (`ascii-dag` 0.9.1, `algorithms/sugiyama/subgraph.rs`). Each layer is partitioned into per-subgraph blocks held in a `HashMap`, the blocks are sorted by average position, and blocks with equal averages keep hash order. **Fixed** by the upgrade to 0.11.0, see below.

## The upgrade to `ascii-dag` 0.11.0

`ascii-dag` fixed cause 3 in 0.10.1. A `[patch]` of 0.9.1 was not an option (patches do not reach users of a published crate), and 0.10 changed layouts broadly, so the upgrade came with corrections.

**API.** `add_node_with_size` became `add_node(id, CustomNode { painter: None, .. })`, and `NodeKind` is read from `ascii_dag::ir`. `node_spacing` is honoured since 0.10, so it is pinned to the 3 that 0.9 hardcoded. `level_spacing` is not set: the library's flow coordinate is not read (see `level_offsets` below), and our own gaps stay in step 4.5 of `sugiyama_layout`.

**Corrections**, in `layout/sugiyama/corrections.rs`:

| Change in the library | What it did to us | Correction |
|---|---|---|
| Label and routing rows are budgeted per level, not for the whole graph | 81 snapshot files differed, mostly by a column or two | `level_offsets` computes the flow-axis start of every level as 0.9 did; the library's flow coordinate is not used |
| Blocks and loose nodes are compacted to the leading edge | Chains leaving a subgraph became staircases | `align_loose_nodes` lines lone outside nodes up with their neighbours, outwards from subgraph members |
| Same | A subgraph below another was no longer centred under it | `align_entered_subgraphs` shifts a block that edges only enter, when nothing else is level with it and it is not already under its sources |

Without the first correction every diagram with a label or a long edge moves. It is a copy of library logic that we now own: `routing_slots` follows 0.9.1's row assignment line for line (a source keeps one row and the row widens with each of its edges), which is what makes diagrams without subgraphs render exactly as before.

**Order and the subgraph check.** `corrections::align` runs the passes in the order they need: loose nodes, then the older `smooth_singleton_layers`, then entered blocks (so a block lines up with where smoothing left its sources), then smoothing once more if a block moved. Every move in these passes goes through `move_across`, which undoes a move that would leave a node over a subgraph it is not in. A node the library already placed there stays; the passes only never add one.

**Found by the review of this upgrade and fixed with it:**

- Counting nested borders per level re-walked the subgraph tree for every level: 20 nested subgraphs took 15 s and 22 took 70 s. `stack_at` now counts once per subgraph, and `Graph::find_subgraph` looks the ID up in one pass (it walked down from every top-level entry, a cost that already grew with the square of the depth on master). Debug build: 22 deep 0.01 s, 80 deep 1.34 s (master 1.28 s).
- Right-to-left and bottom-to-top diagrams mirrored each box's top-left corner, not the box, so a wide box swallowed a narrow one beside it: `graph RL` with `A-->B[a very long label here]` drew no `A` (on master too). Step 5 of `sugiyama_layout` now mirrors whole boxes. No snapshot changed.
- Only the `std` and `layout-vertical` features of `ascii-dag` are enabled.

### Layouts that still differ (14 snapshot files, all with subgraphs)

Classes: A better, B equivalent, C worse (one, mild: Subgraphs TB).

| Diagram (files) | Class | Difference |
|---|---|---|
| Perpendicular subgraph (unit, snapshot, corpus x2) | A | 0.9.1 drew box `A` over the subgraph title; `A --> Sub` now sits below the block |
| Supervisor (unit, 2 snapshots, corpus x2) | B | The `beat` edge leaves `Worker` straight, one row higher |
| Wrapped edge label (snapshot, corpus x2) | B | Two fewer blank rows between the two parts |
| Subgraphs TB (corpus x2) | C, mild | The diagram is flush left (39 columns, was 47) and `Backend` is centred under its two sources, but `SW --> API` now takes two bends and enters the block through its side wall, with a `┼` on the border. See "A router tie" below |

Two assertion tests needed their lookup tightened, with the same bound:

- `edges_are_spatially_routed_not_text_summary` compared glyph counts with a render of the same diagram without the edge, which 0.9.1 drew with `Alpha` and `Beta` overlapping. It now requires the edge in every row between the two boxes. The render with the edge is unchanged.
- `subgraph_bottom_border_has_at_most_one_junction_glyph` skipped the border row because an edge label now shares it, outside the box.

### A router tie that the new positions exposed (not fixed here)

The side-wall entry in `subgraphs_tb` is the router's doing, not the layout's. The path search (`Grid::route_edge_with_inner_cost`) keeps one cost per cell and starts every horizontal-first route facing Right, so a first move to the Left pays a corner. At the cell above the target that ties the one-bend route with the two-bend detour, and whichever is found first wins. On 0.9.1's positions the same tie happened to fall the other way.

Tried and reverted: starting a horizontal-first route facing its target's side. It fixes `subgraphs_tb` and makes five more fixtures symmetric (`diamond_branches`, `fork_in_tb`, `back_edge_td_cycle`, `multiline_label`, `b7_tb_sibling_subgraph`), but it is a router change far wider than this upgrade. Measured on `0737ccd`, before the review fixes: of 2,000 random flowcharts without subgraphs, 947 render differently (61 without it), and `┼` glyphs go from 2,900 to 2,971 (219 diagrams with more, 152 with fewer); with subgraphs, from 7,647 to 7,779. The same rule for vertical-first routes also cost a crossing in `edge_crosses_subgraph_boundary` (8 to 9). A fix belongs in a router change with its own ceiling, where the search keeps a cost per cell and direction.

### Tried and rejected: the library's own level spacing

Dropping `level_offsets` and using the library's flow coordinate would remove about 100 lines. Measured: 69 snapshot files change, and most diagrams get 2 to 8 columns narrower, because unlabelled levels in a diagram with labels shrink from 6 columns to 4. Rejected because that gap is what the horizontal arrow tails of PR #82 turn in: with it, #82's `compact_fan_in_keeps_arrow_strokes_and_long_label_clear_of_its_line` fails (4 arrows with a stroke, 5 expected) and so does its crossing-guard test. The roadmap entry "Sugiyama sub-phase 4b" stays open for doing this deliberately, with the gaps retuned.

Checked on 2026-12-30: this branch (`11d7834`) merged locally with PR #82's head (`e467e0c`) passes all 1,244 crate tests with no snapshot pending. The only conflict is the changelog text, so the code of the two can merge in either order.

### Measured on random graphs

2,000 flowcharts each, 4 to 8 nodes, 0.9.1 (`bd9c936`) against `11d7834`. All figures are read from the rendered text: a node counts as inside a subgraph when its whole box is within the border of a subgraph it is not a member of, and as on a border when the two overlap otherwise.

| | 0.9.1 | 0.11.0 |
|---|---|---|
| Without subgraphs: identical renders | | 2,000 of 2,000 |
| With subgraphs: identical renders | | 122 of 2,000 |
| With subgraphs: boxes overlapping or a label lost | 78 | 0 |
| With subgraphs: outside node drawn inside a subgraph | 1,145 | 153 |
| With subgraphs: outside node drawn on a subgraph border | 737 | 91 |
| With subgraphs: `┼` on a subgraph border | 3,367 | 4,621 |
| With subgraphs: `┼` elsewhere | 3,461 | 4,040 |
| With subgraphs: total columns | 72,685 | 72,788 |
| With subgraphs: total rows | 52,465 | 53,001 |

0.9.1 figures vary a little between runs because its output does.

A second sample from the review (480 inputs: one, two and nested subgraphs, and subgraphs with their own direction; varied label widths) has a node on a border in 150 inputs on 0.9.1 and in 38 now. 14 of the 38 were clean in the one 0.9.1 run they were compared with.

**The overlap noted at the top** is gone: the minimal tie (`SUBGRAPH_BLOCK_TIED_WITH_A_NODE`) rendered 2 ways in 40 runs on 0.9.1 and 1 way now, without overlap either time; three random inputs that overlapped in 18 to 40 of 40 runs on 0.9.1 overlap in none now.

### Still imperfect

- **More crossings in dense subgraph diagrams.** 878 of 2,000 have more `┼` glyphs than before and 456 have fewer. Most of the rise (1,254 of 1,833) is on subgraph borders: a node that 0.9.1 drew inside a subgraph it does not belong to is now outside, and its edges cross the border to reach it. The rest (579) are edge-over-edge crossings from the library's new placement. The subgraph check in `move_across` accounts for about 1,000 of the total: without it there are fewer `┼`, but 830 outside nodes inside a subgraph instead of 153.
- **Outside nodes still inside or on a subgraph (153 and 91 in 2,000).** These come from the library's placement and from the pass that turns a subgraph with its own direction. The alignment passes are tested not to add any (`aligning_puts_no_node_on_a_subgraph_it_is_not_in`), but nothing here moves a node out.
- **A subgraph with its own direction can push a member onto a node beside the block**, as on 0.9.1 (for example `graph TD`, `subgraph S` with `direction RL` holding a wide node, and a node level with it outside). `no_node_lands_on_another` leaves such subgraphs out for that reason.
- **`subgraphs_tb`** is the one fixture and the one gallery diagram (of 39) that is drawn worse; see "A router tie" above.
