# Issue 70: horizontal fan-out arrow attachments

**Status: fixed by PR #82** (original work by @ppdbb) for LR/RL diagrams with plain solid arrows and no subgraphs. The shipped design, its limits and its measurements are in the last three sections. The sections before them record the first investigation, which shipped nothing.

## First investigation (history)

Scope ceiling at the time: at most 250 runtime lines changed, at most 12 intentional snapshot updates, zero regressions tolerated. Changes are limited to flowchart routing and its regression coverage. Failed approaches will be reverted and recorded here.

The reported LR fan-out must draw a horizontal stroke immediately before every right-pointing arrowhead, including the upper and lower destinations; ASCII must preserve the same connectivity. Mirrored RL, fan-in, labelled decisions and vertical flows need coverage.

No existing implementation PR was found: open PRs are dependency updates, and the sole issue cross-reference is a closed downstream release PR.

## Evidence

The first regression ran before implementation and failed at the upper LR arrow, column 9: the preceding cell was a space, expected `─`. The tests require exactly three destination arrows, so deleting an arrow cannot satisfy the assertion. Extended reproduction also covers RL, fan-in and the labelled decision/back-edge example in both character sets.

Run `scripts/reproduce-issue70.sh`. The original standalone reproduction now runs as the `issue_70_arrow_approaches` integration test in the normal workspace suite.

## Reverted attempt: eager dogleg routing

Routing every non-aligned horizontal edge through an H-V-H lane fixed the reproduction but changed 24 snapshots, beyond the ceiling. The least-occupied lane policy failed the existing node-halo regression; first-clear shared lanes fixed that but introduced an architecture crossing (0 to 1). Both policies are reverted; no snapshot was accepted. The second experiment below tested repairing only an already-selected path whose final vertical segment disagrees with a horizontal arrow.

## Reverted attempt: repair only an invalid final approach

Moving only an already-selected path's final vertical run two columns upstream also fixed the three LR/RL reproductions. It still changed 20 snapshots and failed the node-halo regression. Crossings increased from 5 to 11 for dense bipartite graphs, from 8 to 9 at a subgraph boundary, and from 1 to 2 for dense fan-out. This implementation is also reverted; no runtime change or snapshot update ships.

## Original investigation decision

At the end of the first investigation issue #70 was confirmed and still open. Neither attempted local correction met the declared scope or zero-regression requirement. A proposed next direction is to integrate destination-approach constraints into path selection and crossing costs, rather than rewriting the chosen path afterward; these experiments do not establish that this is the only safe solution. This investigation does not expand the agreed scope or create a follow-up issue. The existing topology/crossings corpus must remain the acceptance gate alongside the exact arrow-tail reproduction.

## Shipped design (PR #82)

The direction proposed above is what shipped: the approach is part of path selection, not a rewrite of a finished path.

1. **Gate** (`supports_horizontal_tails`): the diagram is LR or RL, has no subgraphs, and every edge is a solid line with a plain arrow at its end and nothing at its start. Node shape does not matter.
2. **Per edge**: when the columns are at least three apart and no other forward edge competes for lanes inside the edge's bounding rectangle (`isolated_corridor`), the edge is routed by A* with a penalty for arriving vertically at the tip or the cell before it. The penalty costs more than one bend and less than a crossing.
3. **Crossing guard** (`route_guarding_crossings`): one edge cannot see that its tail will make a later edge cross it. So the finished routing is judged as a whole. If it contains any four-way cell, the diagram is routed again without the preference, and the preferred result is kept only when it has no more four-way cells than the plain one. Ties keep the tails.
4. **Labels**: a label slides off a vertical leg of its own edge (every line of the label counts). All arrowheads and `○`/`×` endpoint markers are drawn before any label is placed, and labels avoid them. When no clean position exists, the label goes where it does the least harm, scored over all of its lines: another label or the grid edge is never accepted, then subgraph borders, then node boxes and markers, then edge lines.

The 12-snapshot ceiling of the first investigation was exceeded on purpose: 28 snapshot files changed, each reviewed. In the ones compared side by side the turn moves two columns away from the target box. `state_fork_join_full` and `state_circuit_breaker` read about the same as before, not better.

## Rejected while reviewing PR #82

- **Charging A* for a turn inside another edge's cell.** Two corners sharing a cell draw as `┼` although nothing crosses. The charge removed those cells but also blocked legitimate merges into a shared line: in 2,000 random graphs it erased arrowheads in 5 and added crossings in 8. Master has these shared corners at the same rate as the PR, so the flaw is older than this change and is left alone here.
- **Choosing per edge between the preferred and the plain path.** The crossing is usually made by a later edge, so the earlier edge cannot see it. It did not remove the crossing in the reviewed example.
- **A third pass that disables the preference only for the edges involved in a four-way cell.** It recovered at most 4 arrowheads in 6,000 graphs.
- **Lifting the gate for subgraphs or dotted/thick edges.** Label placement there is tuned to the old paths; lifting it broke labels or added crossings.

## Limits

- Diagrams with subgraphs, dotted or thick edges, or links that are not a plain arrow keep the old routing, as do crowded fan-outs where lanes overlap.
- With no room to turn (very narrow `--width`, the `--native` layout, RL diagrams whose target node is wider) the old vertical approach can remain.
- A diagram that falls back in the crossing guard keeps the old arrows everywhere. In 6,000 random graphs this gave up 19 of about 7,200 improved arrowheads (prototype measurement).
- The guard only promises that the preference is never worse than plain routing. Plain routing can still draw `┼`.
- Routing a gated diagram that contains a four-way cell takes two passes. Release build, one run each: a 300-edge LR graph 0.95 s on master and 1.86 s here; a 22-edge graph 4.2 ms and 4.7 ms per render including process start.

## Measurements (head of PR #82 after review fixes, against master `9bb3c72`)

Random graphs of 3 to 7 nodes, 1,000 per family, four-way cells counted from the routed paths (drawn `┼` counts mislead, because master often hides a crossing under a label):

| Family | More four-way cells | Fewer | Fewer arrowheads | Damaged label words (master → here) |
|---|---|---|---|---|
| LR/RL, one-line labels | 0 | 34 | 0 | 0 → 0 |
| LR/RL, multi-line labels | 0 | 35 | 0 | 378 → 0 |
| TD/BT, one-line labels | 0 | 0 | 0 | 2 → 2 |
| TD/BT, multi-line labels | 0 | 0 | 0 | 267 → 0 |
| LR/RL, dotted and thick edges | 0 | 0 | 0 | 301 → 0 |

Arrowheads without a horizontal stroke in the two gated families: 5,767 on master, 3,302 here.

Subgraph diagrams cannot be compared the same way: master lays some of them out differently from run to run on the same input, including layouts where two nodes overlap. Counting only inputs that render identically three times on both sides (1,840 of 2,000), 1 was worse on arrowheads or label words and 533 were better; the one worse case is that same run-to-run layout difference, which master shows in 23 of 40 runs of that input.

## Validation

The standalone reproduction failed before the path-selection change: 2 of its 12 cases passed on master and all 12 pass with the PR. Review findings and their fixes are recorded on PR #82.
