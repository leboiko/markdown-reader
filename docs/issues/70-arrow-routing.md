# Issue 70: horizontal fan-out arrow attachments

Scope ceiling: at most 250 runtime lines changed, at most 12 intentional snapshot updates, zero regressions tolerated. Changes are limited to flowchart routing and its regression coverage. Failed approaches will be reverted and recorded here.

The reported LR fan-out must draw a horizontal stroke immediately before every right-pointing arrowhead, including the upper and lower destinations; ASCII must preserve the same connectivity. Mirrored RL, fan-in, labelled decisions and vertical flows need coverage.

No existing implementation PR was found: open PRs are dependency updates, and the sole issue cross-reference is a closed downstream release PR.

## Evidence

The first regression ran before implementation and failed at the upper LR arrow, column 9: the preceding cell was a space, expected `─`. The tests require exactly three destination arrows, so deleting an arrow cannot satisfy the assertion. Extended reproduction also covers RL, fan-in and the labelled decision/back-edge example in both character sets.

Run `scripts/reproduce-issue70.sh`. It builds a temporary standalone test crate against this checkout and exits nonzero while the bug remains. It does not add ignored or failing tests to the normal workspace suite.

## Reverted attempt: eager dogleg routing

Routing every non-aligned horizontal edge through an H-V-H lane fixed the reproduction but changed 24 snapshots, beyond the ceiling. The least-occupied lane policy failed the existing node-halo regression; first-clear shared lanes fixed that but introduced an architecture crossing (0 to 1). Both policies are reverted; no snapshot was accepted. The second experiment below tested repairing only an already-selected path whose final vertical segment disagrees with a horizontal arrow.

## Reverted attempt: repair only an invalid final approach

Moving only an already-selected path's final vertical run two columns upstream also fixed the three LR/RL reproductions. It still changed 20 snapshots and failed the node-halo regression. Crossings increased from 5 to 11 for dense bipartite graphs, from 8 to 9 at a subgraph boundary, and from 1 to 2 for dense fan-out. This implementation is also reverted; no runtime change or snapshot update ships.

## Decision

Issue #70 is confirmed and remains open. Neither attempted local correction met the declared scope or zero-regression requirement. A proposed next direction is to integrate destination-approach constraints into path selection and crossing costs, rather than rewriting the chosen path afterward; these experiments do not establish that this is the only safe solution. This investigation does not expand the agreed scope or create a follow-up issue. The existing topology/crossings corpus must remain the acceptance gate alongside the exact arrow-tail reproduction.

## Validation

Final workspace checks and review are recorded in the PR review report. The standalone reproduction is expected to fail until the routing defect is fixed; its failure is evidence, not a green gate.
