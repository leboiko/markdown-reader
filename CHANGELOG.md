# Changelog

All notable changes to `markdown-tui-explorer` are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- `--section` no longer selects or truncates sections at `#` comments inside
  fenced code blocks (#85).

## [1.36.0] - 2026-11-23

### Dependencies

- Merge reviewed Dependabot updates #46, #47, #60, #61, #63, #64, #65 and #67:
  Nix actions, base64, Mermaid SVG renderer, directories, SVG rasterizer,
  HTTP test tooling and the patch/minor group. Preserve the existing security
  lockfile fixes and require every SVG renderer smoke fixture to succeed. The ascii-dag #62 upgrade remains blocked by layout regressions.

### Fixed

- Let CLI commands shut down their worker runtime cleanly instead of bypassing
  destructors with process exit.
- Release obsolete diagram/formula allocations when replacing, saving or closing
  documents, and remove stale diagram height metadata. Preserve entries still
  referenced by other tabs. Add lifecycle regressions and repeatable memory soaks.

- Opening a file from the tree (Enter, `l` or a mouse click) replaces the
  requesting tab. Delayed reads cannot overwrite another tab or supersede a
  newer selection; failed reads preserve the original document. Original fix
  and regression by @Moler1995 in #56; maintainer review adds request ownership
  and delayed-read regressions.

### Security

- Refresh `url` and `cookie` lockfile versions to address RUSTSEC-2026-0592
  and RUSTSEC-2026-0594 found during PR review. Document the maintenance-only
  chrono advisory exception: its date type is part of the public Gantt API.

### Added — Gaia Aether theme

Contributed by @ykzird in #49. A ninth built-in palette: Gruvbox warmth (cream `#f2e5bc` text, moss and
amber hues) on a blue-grey `#181c22` surface, with a dusty-mauve accent.
Select it in the settings modal under **Theme** or with
`theme = "gaia_aether"` in `config.toml`.

Three slots deliberately depart from the source palette, because its literal
values fail the contrast audit in `src/theme/mod.rs::tests`:

- `accent.primary` uses the source magenta `#c98fa0` rather than the source
  accent `#a0607a`. The chosen dark foreground `#181c22` reaches only
  3.62:1 on `#a0607a`, below WCAG AA (4.5:1) for the `on_accent`
  text drawn by the status bar and tab bar. `#a0607a` remains available as
  `accent.alt`.
- `state.selection_bg` is a lightened `#503a4a`. The source selection
  `#261a28` sits 0.16 luminance units from the background surface, below the
  `MIN_SELECTION_DELTA` of 3.0, so a selection highlight would be invisible.
- `state.focus` is the magenta accent, 6.45:1 against the base surface.

The existing audit tests cover the new variant automatically, so the palette
is pinned to the same AA floor as every other theme.

## [1.35.4] — 2026-11-05

### Fixed

- Flowchart nodes labelled `[/]` or `[\]` render as literal rectangles instead
  of panicking when their slanted delimiters overlap (#55).
- Explicit sequence activations span the spacer and note rows after `activate`,
  including nested activations and multiline notes. Notes before the directive
  and inline activations retain their original timing (#54).

- Mermaid CJK/fullwidth labels keep their terminal-cell width and aligned
  borders across grid, sequence, class/ER tables and quadrant charts (#52).
  Combining marks stay attached to their labels. Reported by @worldnine.
- State-note links preserve their final route corner. Nested sequence
  activation bars use distinct lanes with clear labels, including autonumber
  prefixes. Sequence notes keep their text/borders and intentionally cover
  underlying lanes; exposed lane spans remain continuous (#41).
- Non-ASCII class names and Unicode whitespace in class methods/ER
  relationships no longer panic; malformed class-method parentheses return
  a parse error (#50). Original keyword fix and regressions by @worldnine
  in #51; maintainer review also pins exact AST and diagnostic assertions.
- Update Rustls to 0.23.45 and rustls-webpki to 0.103.15 in the lockfile,
  resolving RUSTSEC-2026-0285 found by the local advisory gate.

### Security

- Build on Dependabot's #45 update commit, preserving its authorship, and refresh
  pulldown-cmark to 0.13.6, Rustls to 0.23.46, rustls-webpki to 0.103.16,
  webpki-roots to 1.0.11 and Tokio to 1.54.1 to clear current advisory failures.

### Changed

- Bundle `mermaid-text` 0.58.0. Its public `Activation` model adds `start_note`;
  applications constructing spans can set it to `None` for message-based timing.

- Recognized WezTerm sessions prefer the iTerm2 image protocol after a
  successful terminal query, including `TERM_PROGRAM` detection in WSL.
  Unicode math fallback renders `\tag{1}` as `(1)` (#48). The equation raster
  and protocol routing are tested; the reported WezTerm/WSL display still
  requires verification in that terminal; issue #48 remains open.

## [1.35.1] — 2026-08-31

### Fixed — Mermaid quoted and delimiter-containing labels (#40)

The bundled `mermaid-text` is now 0.57.2. Flowchart labels retain semicolons,
literal newlines, unmatched quote characters, and embedded pipes instead of
being split into ghost nodes or truncated edges. Quoted shaped labels no longer
draw their structural quote marks, and Mermaid's decimal `#34;` entity renders
as `"`. Unicode and ASCII regressions pin the exact parsed nodes, labels, and
edges, including consecutive labeled edges so a greedy parser cannot pass.
Balanced quotes protect structural characters, malformed/comment lines cannot
consume later valid statements, and pipe-rich labels are scanned linearly.

The same embedded-pipe defect was found and fixed in block-diagram edge labels.
Reported by @jserv in #40.

## [1.35.0] — 2026-08-31

### Added — high-fidelity typeset math via RaTeX (#35)

Block math (`$$…$$`) can now be typeset properly and drawn inline as a real
image, instead of being flattened onto a single text baseline. Requested by
@Greatz08 (#35).

`latex_to_unicode` is a 1-D renderer: it has one line to work with, so a
nested fraction collapses to `((a)/(b))/(c)`, a matrix loses its rows, and
limits stop sitting under their `∑`. Unicode also only has super/subscript
glyphs for digits and a handful of letters, so anything outside that set
silently drops to inline characters.

Setting `math_mode = "image"` routes block math through
[RaTeX](https://github.com/erweixin/RaTeX) — a pure-Rust, KaTeX-compatible
engine — which lays the formula out properly and rasterises it to a PNG.
`ratatui-image` then draws it with whatever graphics protocol the terminal
speaks. KaTeX fonts are compiled in via `embed-fonts`, so there is nothing
to install and no runtime font lookup. Glyphs are drawn in the active
theme's foreground colour on a transparent background, so a formula
composites onto the document rather than punching an opaque rectangle
into it.

**This is opt-in and off by default.** `math_mode` defaults to `text`, and
in that mode the renderer emits exactly the bytes it did before — the
existing inline Unicode box, unchanged. Switch it in `config.toml` or under
the new **Math** section of the `c` settings popup.

Every failure path degrades to the Unicode box rather than to something
worse, with the reason shown in the block's footer alongside the raw LaTeX:

- terminal has no graphics protocol, or we are inside tmux
- the formula does not parse (the footer names the offending command)
- the formula lays out to nothing
- the natural raster would exceed the safe pixel budget

Inline math (`$…$`) stays Unicode in both modes — it has to sit on a text
baseline inside a wrapped paragraph, where a terminal image cannot be
placed. HTML export is unchanged for the same reason.

Also configurable: `math_max_height` (default 20) bounds how many display
lines an image-rendered formula may occupy.

New dependencies: `ratex-parser`, `ratex-layout`, `ratex-types`, and
`ratex-render` (with `embed-fonts`), all MIT. The integration uses RaTeX
0.1.14's parser/layout depth guards, bounds raster allocations before PNG
creation, and tags background requests so an older theme render cannot replace
a newer result for the same formula.

## [1.34.77] — 2026-08-31

### Fixed — YAML / TOML frontmatter is no longer parsed as markdown (#36)

A leading `---` (Obsidian, Jekyll, backlog.md) or `+++` (Hugo, Zola)
frontmatter block was fed straight into the markdown parser. The delimiters
became thematic-break rules and the metadata became markdown, so a YAML
sequence followed by another key rendered wrong: with

```yaml
tags:
  - alpha
  - beta
status: draft
```

`status: draft` was swallowed into the `beta` list item, because markdown
needs a blank line to close a list and YAML does not. Reported by
@hhoeflin (#36).

Frontmatter is now recognised as document metadata and rendered as its own
syntax-highlighted box, labelled `frontmatter` in the top border. Only a
block at the very start of the file qualifies — a mid-document `---` is
still a thematic break.

The option set is now shared by every parser in the app, so the same
document is read the same way everywhere:

- **Viewer** — labelled `frontmatter` box, highlighted as YAML or TOML.
- **`--export-html`** — a `<section class="frontmatter">` with a caption,
  instead of an `<hr>` plus a mangled `<ul>`.
- **`--check-links`** — frontmatter is skipped, so a `[…](…)`-shaped YAML
  *value* is no longer reported as a broken link, and a `#`-prefixed line
  inside frontmatter no longer supplies a phantom heading anchor.
- **`--section`** — a `#` comment inside frontmatter is no longer matched
  as an H1. It uses the shared parser's exact metadata boundaries, including
  YAML's `...` closing delimiter and malformed-block fallback.

Source-line mapping is preserved across the block, so hybrid edit mode and
the outline picker still land on the right rows in a document with
frontmatter.

## [1.34.76] — 2026-08-29

### Fixed — mermaid-text self-loop and back-edge routing (#42)

Bumps the bundled `mermaid-text` to 0.57.1. LR rectangle flowchart self-loops now
render as complete leave-and-return routes, and multiple feedback edges retain
all arrow tips and source connectors without damaging node borders. Reported
by @jserv in #42.

Also updates the lockfile-only dev-test dependency `h2` to the patched 0.4.19
release for RUSTSEC-2026-0258.
## [1.34.75] — 2026-07-21

### Changed — bundle mermaid-text 0.57.0

Bumps the bundled `mermaid-text` to 0.57.0, which adds an opt-in hard
`max_width` budget (`RenderOptions::max_width_strict` → `Error::TooWide`)
for embedders with a fixed panel width (#32). No user-visible change to the
viewer itself — the diagram pane continues to render at natural width.

## [1.34.74] — 2026-07-15

### Fixed — mermaid-text UTF-8 safety (#29)

Bumps the bundled `mermaid-text` to 0.56.1, which fixes panics and silent
label corruption when rendering mermaid diagrams that contain non-ASCII
(e.g. Cyrillic) text — byte offsets were being used where character offsets
were expected. Concretely, a mermaid **sequence** diagram with a non-ASCII
participant/keyword line could **crash the viewer**, and a non-ASCII
**flowchart** could render a corrupted diagram (brackets leaking into
labels, nodes dropped). See the mermaid-text 0.56.1 changelog for the full
list of parser fixes. Reported and originally fixed by @vshylov (#29, #30).

## [1.34.73] — 2026-06-22

### Changed — dependency bump: ratatui-image 11 (#24)

Upgraded `ratatui-image` 10.0.7 → 11.0.5 and picked up the latest
ratatui 0.30.x patch releases via the lockfile (ratatui 0.30.1 →
0.30.2, plus the companion core/crossterm/widgets/macros/termwiz
crates). v11 requires ratatui `^0.30.1`, so no ratatui major bump
was needed.

The only source change v11 forced is in `compute_cell_height`:
`Picker::font_size()` now returns a `FontSize` struct (`{ width,
height }`) instead of a `(u16, u16)` tuple, so the per-cell pixel
height is now read via `.height`. No user-visible behaviour change.

## [1.34.72] — 2026-06-17

### Fixed — file-tree focus correctness (#16, #17)

Two related file-tree focus bugs, shipped via #20.

- **#17 — tree cursor no longer snaps back to the open file.** The
  filesystem watcher fired `TreeDiscovered` on every change and the
  handler unconditionally re-revealed the active tab's file, yanking
  the user's selection back (~1×/sec on noisy filesystems such as
  Chrostini, whose inotify emits spurious `IN_ACCESS` events).
  `FileTreeState::rebuild` now preserves the selection by path across a
  refresh, and `TreeDiscovered` only aligns the tree to the open file
  on the first discovery. Intentional reveals (open, search jump, link
  pick) keep calling `reveal_path` at their own sites.
- **#16 — focus can no longer be stranded on a hidden file tree.**
  Several handlers set `Focus::Tree` without checking `tree_hidden`.
  Added `focus_tree_or_viewer()` and routed the 8 affected sites (Tab,
  last-tab close, search-Esc, copy-menu Enter/Esc, FocusLeft,
  ExitSearch, mouse tab-close) through it.

Pinned by 10 regression tests (`watcher_rediscovery_preserves_user_tree_selection`,
`tree_realigns_only_until_first_alignment`, `reveal_path_sets_aligned_only_on_a_real_match`,
and the per-entry-point `*_respects_hidden_tree` set).

## [1.34.70] — 2026-05-14

### Added — `Auto` text-backend selector

`MermaidTextBackend::Auto` joins `Sugiyama` and `Native` in the
settings popup (`c` → Mermaid section). It is opt-in for this
release; `Sugiyama` remains the default. The heuristic resolves
`Auto` to `Native` only when the source contains a `subgraph` block
with an inner `direction` override — the documented Sugiyama
coverage gap pinned by `backend_threads_through_render_with_options`.
Every other shape resolves to `Sugiyama`, so users who do not pick
`Auto` see byte-identical rendering.

Detection is lexical (depth-counted `subgraph` / `end` with
keyword-bounded `direction` matching) — no double parse and no
mutation of the existing render path. The resolution helper
`to_layout_backend(MermaidTextBackend, &str)` flows through both
`try_text_render` and `try_text_render_with_gaps` so the modal
`+`/`-` zoom path honours the user's choice too. Pinned by six new
tests: `auto_prefers_native_when_subgraph_has_inner_direction`,
`auto_does_not_prefer_native_for_flat_dag`,
`auto_does_not_prefer_native_for_plain_subgraph`,
`auto_prefers_native_for_any_nested_direction_value`,
`auto_detection_requires_keyword_boundary`, and the load-bearing
`auto_routes_to_expected_backend` (byte-equality vs the explicit
backend forms — strongest possible regression guard).

`mermaid-text` is unchanged at 0.56.0 — the new selector lives
entirely in the app's resolution layer, so the gallery output is
byte-identical for existing users.

Scope and shipping notes in
`docs/scope-mermaid-backend-selection.md`. The deviation from the
original scope doc (Auto opt-in rather than default) is documented
there with rationale: "narrow gating envelope first", queue the
promotion to default for a follow-up release once `Auto` has a
release cycle of field exercise.

## [1.34.58] — 2026-05-05

### Fixed — Singleton-layer smoothing (mermaid-text 0.45.0)

When ascii-dag inserts long-edge dummy nodes during coordinate
assignment, a layer can end up containing a single visible node
that still carries the perpendicular offset induced by hidden
dummies after the dummies are dropped. Visible in the README's
`Worker` node floating above the `RabbitMQ → Worker → PostgreSQL`
corridor. New post-pass in `sugiyama_layout` recenters singleton
visual layers against the median of their real neighbours.

Conservative by design: singleton-only (no ordering changes),
transit-only (sources/sinks excluded after observing they add
crossings), and operates on an immutable position snapshot for
deterministic output. Pinned by
`singleton_dependency_layer_tracks_neighbor_median`.

26 snapshots updated, all Bucket A (improvement) or Bucket B
(neutral reorganisation). 19/19 crossings tests still pass.

## [1.34.57] — 2026-05-05

### Fixed — Bug 4 + two parser features (mermaid-text 0.44.0)

- **Bug 4 closes the renderer-side launch-quality plan.** Foreign-halo
  eviction in the post-routing nudging pass shifts route runs out of
  non-endpoint node halos. The diamond-join fixture's `│ B │├────┐`
  artifact (B's right halo column carrying a `├` from a route between
  A and Z) becomes `│ B │─┼───┐` with the corner pulled outside the
  halo. Reuses the Bug 5 nudging infrastructure for the apply step.
- **`A & B --> C` fan-out shorthand** now expands into the cross
  product of edges per Mermaid's spec.
- **Inline-label dotted/thick edge syntax** (`A -.LABEL.-> B`,
  `A ==LABEL==> B`) now parses as a labeled edge instead of
  collapsing the whole line into one node label.

All 9 bugs from `docs/scope-launch-quality-plan-2026-05-04.md` are
either fixed (7) or documented as design limitations with
workarounds (2: Bug 6 `direction TB` inside `LR`, E1 ER spine label
alignment). The two parser bugs (P1, P2) surfaced by the
intuition-v2 recommendation-engine notes are also fixed.

## [1.34.56] — 2026-05-05

### Fixed — Three more launch-quality renderer fixes (mermaid-text 0.43.0)

- **Bug 1 — Subgraph border no longer overlaps downstream node box**
  when a `direction TB` override inside `graph LR` inflates the
  cluster's bounding-box width via `parallel_label_extra`. New
  Sugiyama post-pass mirrors the Native LR branch's
  `layer_parallel_label_extra_width` invariant. Visible artifact
  `┌│──────────┐` (Heartbeat box pierced by Supervisor's right
  border) → clean `│       ┌───────────┐` separation.
- **B1 — State-diagram terminal `[*]` markers now render at the
  rightmost layer.** Sugiyama longest-path layering placed the
  `__end__` synthetic node at level 1 for short paths like
  `Idle → [*]`, leaving Paused at level 3 — the final state
  rendered mid-graph. New post-pass detects sinks whose id starts
  with `__end__` and promotes them to `max_level` with a non-
  colliding within-layer slot. Diagram 6 of the gallery now
  renders the final state in the rightmost layer.
- **Bug 5 — Parallel back-edge corridors now share a single
  perimeter row.** Post-routing nudging pass in the new
  `crate::layout::nudge` module detects horizontal back-edge
  segments at adjacent rows with overlapping col ranges and shifts
  the inner one onto the outer's row. `└──┴──┴──┘` shared corridor
  instead of two stacked `└──┘` rows.

Two router-local prior attempts at Bugs 4 and 5 (commits 4ebaa6f,
516206b) were reverted because A* cost-tweaks change upstream
routing decisions that ripple into specific cells with load-bearing
direction-bit conventions. The post-routing nudging pass operates
on path data after topology is fixed, structurally preserving
those conventions. Bug 4 remains documented as a known limitation
pending segment-level eviction work.

## [1.34.55] — 2026-05-04

### Fixed — Launch-quality renderer polish (mermaid-text 0.42.6)

Two visible-quality fixes from the launch-quality plan:

- **Subgraph bottom borders no longer accumulate junction glyphs**
  (`╰┼──────┼──────┼──╯` → `╰─────────────╯`) when 2+ outgoing edges
  cross. Affects every diagram with a high-fan-out member inside a
  subgraph.
- **Perimeter back-edge labels** are now biased toward the source
  endpoint rather than the perimeter midpoint, putting labels like
  "stop", "resume", "done" visually adjacent to where the action
  starts rather than floating mid-route.

5 known limitations documented with workarounds in
`docs/mermaid-gallery.md` and `crates/mermaid-text/CHANGELOG.md` —
all visible-but-functionally-correct cases that need cross-backend
layout-engine work.

## [1.34.54] — 2026-05-04

### Fixed — idle CPU spike when terminal has mouse capture

The TUI consumed all of one CPU core after sitting idle for a while
when the user's cursor passed over the terminal area. Root cause:
`EnableMouseCapture` is on at startup, and many terminals (Ghostty,
Kitty, iTerm2, modern xterm with SGR mouse mode) emit a stream of
`MouseEventKind::Moved` events for every cell the cursor crosses —
even with no button pressed. Each event reached the input thread,
got forwarded to the action channel, woke the main loop, and
triggered a full UI redraw. With ~60 motion events per second, the
redraw loop pegged CPU.

Fix: drop `MouseEventKind::Moved` events at the input boundary.
No handler in the codebase reads `Moved`, so this is safe — clicks,
scrolls, drags, and resize events all still pass through unchanged.

Pinned by 4 unit tests in `src/event.rs`:
- `mouse_moved_events_are_dropped`
- `non_motion_mouse_events_pass_through`
- `key_press_passes_release_drops`
- `resize_events_pass_through`

The `event_to_action` helper is now an extracted pure function so the
input-boundary policy is testable.

## [1.34.53] — 2026-05-03

### Fixed — Path B polish (mermaid-text 0.42.5)

- **State-diagram back-edge perimeters** use a clean corner glyph
  (`┘`/`└`) instead of a T-junction (`┴`) at the source exit point.
  The "done" back-edge in the canonical composite-state example no
  longer leaves an orphan junction glyph mid-air.
- **Note interiors** (`note right of X` / `note left of X`) are
  guaranteed free of routing glyphs by an explicit regression test —
  Path A's earlier fixes already kept routes out of notes; this just
  pins the behaviour.

### Known limitation, documented for future work

- State diagrams where a `[*]` final state is on a SHORT path while
  other states sit on a LONGER path render the final state mid-graph
  rather than at the visual end. See `docs/mermaid-gallery.md` Basic
  state machine section for the workaround.

## [1.34.52] — 2026-05-03

### Fixed — Path A polish: 6 rendering-quality fixes (mermaid-text 0.42.4)

This release bundles six independent fixes that each address a
visible quality concern flagged during the pre-launch gallery audit:

- **Quadrant charts** no longer truncate point labels at the right edge.
- **Architecture-beta** diagrams render tighter (no excessive vertical
  whitespace between groups).
- **Subgraph title bars** no longer get pierced by `┼` junction glyphs.
- **Edge labels** are no longer flush against thick or dotted line
  glyphs (`━━━labelled` → readable separation).
- **Merging arrow tips** at shared destinations distribute
  symmetrically (not on adjacent rows).
- **Parallel-edge labels** at decision/choice exits distribute across
  the fan corridor instead of stacking adjacent.

See `crates/mermaid-text/CHANGELOG.md` for technical detail on each
fix and the failing-reproduction tests guarding against regression.

## [1.34.51] — 2026-05-03

### Fixed — xy-chart line markers now appear on every data point (mermaid-text 0.42.3)

`xychart-beta` charts that combine a bar and a line series now show a
`●` marker at every data point. Previously the marker was overwritten
by the rising-edge corner glyph during line connector drawing, so a
12-month line with a single peak (e.g. the canonical sales-revenue
example) only showed dots on the descending half. This was the
"missing balls Jan–Jun" issue.

## [1.34.50] — 2026-05-03

### Fixed — leading blank rows on Sugiyama-rendered diagrams (mermaid-text 0.42.2)

Flowcharts, state diagrams, and architecture-beta diagrams that go
through the Sugiyama layout backend (the default since `mermaid-text`
0.17.0) no longer render with 1–5 empty rows above their first
content row. Most visible on diagrams with back-edges or composite
states, where Sugiyama's top routing corridor stayed empty when the
back-edge was routed elsewhere. Pure cosmetic fix; layouts and
geometry are unchanged.

## [1.34.49] — 2026-05-02

### Fixed — mindmap trunk no longer disconnects from children (mermaid-text 0.42.1)

The trunk `│` that drops from the rounded root box of a mindmap now
connects to its first level-1 child. Before this fix the trunk
terminated mid-air and the children rendered at column 0, leaving a
visible gap. Most noticeable on mindmaps with the root labelled
`mindmap` (the renderer's own canonical example).

## [1.34.48] — 2026-05-02

### Added — `mermaid_text_backend` config (sugiyama / native)

A new `mermaid_text_backend` setting picks the layered-layout engine used
to render text-mode flowchart and state diagrams. `mermaid-text` has
shipped two backends since 0.17.0; until now the choice was hard-wired
to the in-library default (`Sugiyama`) and could not be changed without
recompiling.

- **`sugiyama`** (the default — preserves existing behaviour) — the
  `ascii-dag`-backed Sugiyama layout with proper crossing minimisation,
  long-edge dummy nodes, and Brandes-Köpf coordinate assignment. Best
  for flat dependency graphs.
- **`native`** — the in-house layered layout that has fuller coverage
  of subgraph-heavy diagrams, parallel-edge groups, and nested
  direction overrides.

Set via the `c` settings popup (two new rows in the **Mermaid** section)
or by editing `mermaid_text_backend = "native"` in `config.toml`. The
choice is honoured by both the inline document render and the modal
`+`/`-` zoom path. Image-mode rendering and non-flowchart diagram types
(sequence, pie, ER, mindmap, beta types) are unaffected.

## [1.34.47] — 2026-05-02

### Fixed — README install URLs now resolve

The release pipeline now publishes unversioned filename aliases for each
prebuilt archive (e.g. `markdown-reader-x86_64-unknown-linux-gnu.tar.gz`
alongside `markdown-reader-1.34.47-x86_64-unknown-linux-gnu.tar.gz`) so
the `releases/latest/download/<asset>` URLs documented in the README
resolve to a real file. `SHA256SUMS` continues to reference only the
versioned canonical archives; the unversioned aliases are byte-identical
copies for download convenience.

## [1.34.46] — 2026-04-30

### Changed — block-beta inline spatial edges (mermaid-text 0.42.0)

Edges between horizontally- or vertically-adjacent blocks in a `block-beta`
diagram are now drawn as inline arrow glyphs (`►` / `◄` / `▼` / `▲`) directly
in the single-character gap between the boxes. Non-adjacent edges fall back to a
short text summary. The "Edges:" header is omitted entirely when all edges are
routable inline. Block grid positions are unchanged.

## [1.34.45] — 2026-04-30

### Changed — sankey-beta proportional bars (mermaid-text 0.41.0)

`sankey-beta` flow lines now include proportional Unicode bars using full-block
and sub-cell eighth glyphs so relative magnitudes are immediately visible. A
single global scale factor keeps bars mutually comparable across the whole
diagram. Source header lines show a `(total: N.N)` annotation.

## [1.34.44] — 2026-04-30

### Changed — architecture-beta spatial edge routing (mermaid-text 0.40.0)

The `architecture-beta` renderer now translates groups/services/edges into the
flowchart Sugiyama pipeline (Path A). Edges are spatially routed with
box-drawing lines rather than listed in a "Connections:" text block. Port
specifiers (`L`/`R`/`T`/`B`) are stored but not yet used for routing (deferred
to Path B).

## [1.34.43] — 2026-04-30

### Fixed — ER cross-row labels no longer overlap (mermaid-text 0.39.3)

When two cross-row relationships targeted the same inter-row gap, their
labels collided into a single garbled token (`describes` + `bills` →
`descbills`). The label placer now staggers labels onto adjacent gap
rows when their column ranges overlap.

## [1.34.42] — 2026-04-30

### Fixed — ER cross-row spine connects to rightmost-in-row entities (mermaid-text 0.39.2)

ER diagram cross-row relationships left a visible gap between the
cardinality glyph and the spine corner for entities sitting alone (or
rightmost) in their grid row — the spine `┘` floated in space with no
`─` stub. Most visible on the 7-entity invoice gallery example, where
INVOICE in the bottom row was disconnected from the spine.

## [1.34.41] — 2026-04-30

### Fixed — applying a theme no longer shifts the cursor near mermaid blocks

Theme change clears `mermaid_cache` so images re-render with the new
background colour. While the async re-render was in flight, the cache
returned `DEFAULT_MERMAID_HEIGHT` (20) for every mermaid block — if a
diagram had previously rendered at, say, 30 cells, `total_lines`
shrunk by 10 and the cursor visually shifted up. When the new render
landed (~100ms later), the height snapped back. Symptom: cursor on the
page would scroll up a little after pressing Enter on a theme, then
snap back on the next keystroke. Only manifested when the cursor was
near a mermaid block.

`MermaidCache` now keeps a `last_known_heights` map that survives
`clear()`. The `height()` lookup falls back to the previous height for
missing or `Pending` entries instead of `DEFAULT_MERMAID_HEIGHT`, so
`total_lines` stays stable across the brief refresh window.

The 1.34.40 cursor_line preservation fix and 1.34.39 mouse-scroll guard
were both real fixes for adjacent bugs, but neither addressed this
mermaid-cache invalidation race.

## [1.34.40] — 2026-04-30

### Fixed — applying a theme no longer resets the viewer cursor

Selecting a theme in the config popup (`c` then Enter) used to reset the
viewer's `cursor_line` to 0 because `tabs.rerender_all` only restored
`scroll_offset` after calling `tab.view.load`. The cursor jumping to the
top of the document looked like the background was scrolling. Now
`rerender_all` saves and restores both `cursor_line` and `cursor_col`
across the rerender (clamped to the new `total_lines`).

The `v1.34.39` mouse-scroll guard from earlier today addressed an
adjacent (but real) bug; this is the actual fix for the user-reported
"background scrolls when I press Enter on a theme" symptom.

## [1.34.39] — 2026-04-30

### Fixed — config popup no longer leaks mouse-scroll to viewer

Mouse-wheel scroll events now stop at the config popup instead of passing
through to the viewer/tree underneath. Previously, opening the config popup
(`c` key) and scrolling caused the document or file tree behind it to scroll
along — the dispatcher only blocked mouse events for the table and mermaid
modals, missing the config-popup case. Adds a regression test that opens the
popup and asserts the viewer's cursor + scroll offset are untouched after a
ScrollDown event.

## [1.34.38] — 2026-04-30

### Fixed — `xychart-beta` x-axis label alignment (mermaid-text 0.39.1)

Bumped `mermaid-text` to 0.39.1. X-axis labels in `xychart-beta` charts no
longer drift left as you move right — each label slot now occupies exactly
the column width, so 12-month sales charts and similar layouts align their
labels under the bars again.

## [1.34.37] — 2026-04-29

### Added — Sequence-diagram note word-wrap + canvas widening (mermaid-text 0.39.0)

Bumped `mermaid-text` dependency to 0.39.0. Sequence-diagram notes now
auto-wrap long text at word boundaries so notes no longer clip silently at the
canvas right edge. The canvas widens automatically when a note contains an
unbreakable word longer than the wrap budget (e.g. `antidisestablishmentarianism`
in a `right of` note). User-supplied `<br>` breaks are always preserved as
authoritative line separators. Per-anchor budgets: `left of` uses the space
available to the left of the lifeline; `right of` defaults to 30 cells;
`over X` defaults to 40 cells; `over X,Y` uses the participant span.

## [1.34.36] — 2026-04-29

### Added — `architecture-beta` diagram support (mermaid-text 0.38.0)

Bumped `mermaid-text` dependency to 0.38.0. Mermaid `architecture-beta`
diagrams (system architecture with groups, services, and port-to-port edges)
now render as labeled group border boxes containing horizontal rows of service
boxes, with a textual connections summary below. Port specifiers (`L`, `R`,
`T`, `B`) are preserved in the connections summary. Top-level services not
assigned to a group appear as standalone boxes above the group section. Phase 1
limitations: icon names are stored but not rendered; junction nodes silently
skipped; no spatial edge routing; services render in a single horizontal row
per group.

## [1.34.35] — 2026-04-29

### Added — `packet-beta` diagram support (mermaid-text 0.37.0)

Bumped `mermaid-text` dependency to 0.37.0. Mermaid `packet-beta` diagrams
(bit-range to field-name mapping) now render as a 32-bit-wide row table:
each row shows a bit-number ruler above it and field labels centred in their
bit cells. Multi-row fields (wider than 32 bits) wrap at the 32-bit boundary;
the label appears in the first fragment only. Single-bit fields display a
truncated label with `…`. Phase 1 limitations: row width is fixed at 32 bits;
no custom colours; `accTitle`/`accDescr` silently ignored.

## [1.34.34] — 2026-04-29

### Added — version-check-on-exit

When you quit the TUI, the app prints a brief upgrade banner to stderr if a
newer version of `markdown-tui-explorer` is published on crates.io.

- A background thread is spawned at TUI startup to fetch the latest version
  (at most once every 24 hours). Results land in a local JSON cache; the exit
  path only reads the cache — no network I/O on quit.
- Cache location: `~/.cache/markdown-tui-explorer/last-version-check.json`
  (platform-specific; uses `dirs::cache_dir()`).
- Opt-out via `config.toml`:
  ```toml
  [updates]
  check_for_updates = false
  ```
- CLI modes (`--export-html`, `--check-links`, `--section`) do not trigger
  the check.
- Banner is printed to stderr so it never interferes with `--export-html >
  out.html` pipelines.
- New crates added: `semver 1.0.28` (version comparison), `serde_json 1`
  (cache serialization; also enables `ureq`'s built-in `json` feature).

## [1.34.33] — 2026-04-29

### Added — `sankey-beta` diagram support (mermaid-text 0.35.0)

Bumped `mermaid-text` dependency to 0.35.0. Mermaid `sankey-beta` diagrams
(CSV-format flow models — `source,target,value`) now render as a grouped
flow listing: each source name with its outgoing flows below as
`──[value]──► target` lines. Phase 1 limitation: this is a tabular flow
summary, not a true proportional-width sankey visualization (which would
require Sugiyama layout). Quoted node names (single or double quotes) and
`%%` comments are honoured. Cycles and non-positive values produce
`Error::ParseError`.

## [1.34.32] — 2026-04-29

### Added — `block-beta` diagram support (mermaid-text 0.34.0)

Mermaid `block-beta` and `block` diagrams are now rendered as a fixed-width
grid of Unicode rectangle boxes with a directed-edge summary below. Blocks are
assigned to grid rows left-to-right; `columns N` sets the grid column count;
`id:N` spans a block across N columns (merging the column widths and gaps into
one wider box). Block labels are centred inside their boxes. Edges are listed
below the grid as `src ──► target` lines. Respects `max_width` via iterative
column-width reduction. Phase 1 limitations: rectangles only (all shapes
normalised); nested blocks and vertical spans are ignored; edge labels appear
in the text summary only, not drawn on the grid.

## [1.34.31] — 2026-04-29

### Added — `xychart-beta` diagram support (mermaid-text 0.32.0)

Mermaid `xychart-beta` and `xychart` diagrams are now rendered as a Unicode
bar/line chart. Bar series use `█` block columns sized to the chart body; line
series plot `●` point markers connected with `╭─╯╰│` curve glyphs. Both
series can be present simultaneously (bars first, line overlaid). The y-axis
shows right-aligned numeric tick labels; the x-axis shows category labels or
numeric range endpoints below a `└─┬─` connector row. Respects `max_width` via
proportional column sizing. Phase 1 limitations: only the last `bar` and last
`line` definition are kept; horizontal orientation is parsed but rendered
vertically; no custom colours.

## [1.34.30] — 2026-04-28

### Added — `requirementDiagram` diagram support (mermaid-text 0.31.0)

Mermaid `requirementDiagram` diagrams are now rendered as a series of
labeled boxes: requirements use straight-cornered boxes (`┌┐└┘`) with a
`<<kind>>` stereotype header and data table; elements use rounded-cornered
boxes (`╭╮╰╯`). Relationships are listed as `source --[kind]--> target` text
below all boxes. Phase 1 limitations: purely vertical layout, relationship arcs
as text summary only, no custom styling.

## [1.34.29] — 2026-04-29

### Added — `quadrantChart` diagram support (mermaid-text 0.30.1)

Mermaid `quadrantChart` diagrams are now rendered as a 2x2 priority matrix
with labeled quadrants and proportionally-placed data points. A horizontal
axis (`─`, `┼`) and vertical axis (`│`, `^`, `v`) divide the canvas into four
quadrants; quadrant labels appear in the correct corners (Q1 top-right, Q2
top-left, Q3 bottom-left, Q4 bottom-right); data points are marked with `·`
and their names and coordinates. Phase 1 limitations: no custom point styling,
no background colours, close-together points may overlap.

## [1.34.28] — 2026-04-29

### Fixed — Per-composite fork/join orientation (mermaid-text 0.30.0)

`<<fork>>` and `<<join>>` shapes inside a state-diagram composite with its own
`direction` keyword now derive bar orientation from that composite's direction
instead of always inheriting the top-level diagram direction. A `<<fork>>`
inside `state Container { direction TB }` in an LR diagram now renders as a
horizontal bar (perpendicular to TB flow) rather than a vertical bar
(perpendicular to the outer LR flow).

## [1.34.27] — 2026-04-29

### Added — `mindmap` diagram support (mermaid-text 0.29.0)

Bumped `mermaid-text` dependency to 0.29.0. Adds the 11th supported Mermaid
diagram type: `mindmap`. Mindmaps are rendered as a vertical Unicode tree with
the root in a rounded box at the top and children branching below using
`├──` / `└──` / `│` tree-drawing glyphs. Phase 1 limitations: all node shapes
are normalised to plain text; `::icon(...)` directives are silently ignored.

### Added — Link validator: `--check-external` HTTP checking implemented

`--check-external` (used alongside `--check-links DIR`) now performs real HTTP
HEAD requests for every `http://` and `https://` link found in the scanned
markdown files. Previously this flag printed a notice and fell back to
internal-only validation.

Implementation details:

- **HTTP client**: `ureq 3.3.0` (sync, lightweight, no async runtime required).
  Compiled with the `rustls` feature; no native-TLS dependency.
- **Concurrency**: up to 10 parallel `std::thread` workers via scoped threads
  (chunked wave processing — a new wave starts only after the current one
  completes). No `rayon` dependency added.
- **Redirects**: followed up to 5 hops (ureq `max_redirects` config).
- **Timeout**: default 10 seconds per request, overridable via the new
  `--external-timeout-secs N` CLI argument.
- **Deduplication**: each unique URL is requested at most once, even if it
  appears in multiple files or on multiple lines.
- **Output**: broken external links are reported with an `[external]` tag in
  the reason field, distinguishing them from internal link failures.
- **Backward compatibility**: without `--check-external`, output and exit
  codes are byte-identical to v1.34.25.

New test coverage: 8 additional unit tests covering 200 OK, 404, 500,
301-redirect chains, DNS failures, connection errors, and end-to-end
`check_dir` integration using a local mock TCP server.

## [1.34.25] — 2026-04-28

### Fixed — Search modal query text invisible on light themes

The query bar in the global search modal used `Span::raw` for the typed
query text — which inherits the terminal's default foreground (typically
light) instead of the theme's `foreground` color. On light themes
(Solarized Light, GitHub Light, Gruvbox Light) the text was invisible
against the modal's elevated-surface background. Now uses
`Span::styled(_, fg(p.foreground))` so the query text contrasts correctly
against any theme.

### Added — Demo GIF + vhs tape script

`docs/assets/demo.md` curated demo content + `docs/assets/demo.tape` vhs
script that produces `docs/assets/demo.gif` for the README. Re-recordable
deterministically via `vhs docs/assets/demo.tape`.

## [1.34.24] — 2026-04-28

### Changed — mermaid-text 0.28.2 (subgraph title pierce fix)

Bumped `mermaid-text` dependency to 0.28.2. Fixes B-title: in TB/LR diagrams
where vertical routes passed through a subgraph's top border row, the seeded
direction bits on border-line cells caused `Grid::add_dirs` to bypass protection
and overwrite title characters with junction glyphs (`┼`). The fix adds
`Grid::clear_dirs` and calls it on each label cell after `write_text_protected`
in `draw_subgraph_border`, restoring `directions == 0` so protection is
honoured. 2 corpus baselines improved (Bucket A), 0 regressions. B9, B12, B3,
and width-budget fixes unaffected.
See `crates/mermaid-text/CHANGELOG.md §0.28.2` for full mechanism details.

## [Unreleased] — 1.34.23

### Changed — mermaid-text 0.28.1 (B3 forward-edge top-border pierce fix)

Bumped `mermaid-text` dependency to 0.28.1. Fixes B3: in LR diagrams where the
longest forward edge from a node exits from the top spread row and both L-routes
are blocked by a NodeBox obstacle, A* was routing the edge upward over the top
of the diagram, corrupting the source node's top border (`┌─────┐────┐`). The
fix adds a `try_u_route` helper that's tried before A* — it sweeps downward for
a free below-obstacle corridor and returns a clean 4-segment path. On failure,
A* still runs as the fallback. 7 corpus and snapshot baselines improved (all
Bucket A), crossing count for architecture_sugiyama 2→0, 0 regressions. B9,
B12, and the width-budget fix are unaffected.
See `crates/mermaid-text/CHANGELOG.md §0.28.1` for full mechanism details.

## [Unreleased] — 1.34.22

### Changed — mermaid-text 0.28.0 (width-budget label wrapping)

Bumped `mermaid-text` dependency to 0.28.0. Adds label-wrap fallback to
`render_with_width`: when gap reduction alone cannot meet the column budget,
node labels are now word-wrapped to a proportionally scaled target width and
re-rendered at minimum gap. Diagrams that already fit the budget are unaffected.
Fixes the md-tui integration request:
https://github.com/henriklovhaug/md-tui/issues/76.
1 corpus snapshot improved (Bucket B: `state_circuit_breaker.width80`
reduced from 412 to 129 display columns), 0 regressions.
See `crates/mermaid-text/CHANGELOG.md §0.28.0` for full mechanism details.

## [1.34.21] — 2026-04-28

### Changed — mermaid-text 0.27.3 (B12 rounded-box bottom pierce fix)

Bumped `mermaid-text` dependency to 0.27.3. Fixes B12: in LR state diagrams
with rounded box nodes (the default state shape), the `back_edge_border_joins`
stamping pass was writing `┬` onto the bottom border row `╰─────╯`, making the
back-edge route look as if it pierces the rounded arc. The fix skips the
border-row `┬` stamp for source nodes whose shape uses a rounded bottom border;
the `┴` on the perimeter path row one cell below already makes the connection
visibly. 16 corpus and snapshot baselines improved (A-class), 0 regressions.
See `crates/mermaid-text/CHANGELOG.md §0.27.3` for full root-cause details.

## [1.34.20] — 2026-04-28

### Changed — mermaid-text 0.27.2 (B9 back-edge perimeter pierce fix)

Bumped `mermaid-text` dependency to 0.27.2. Fixes B9: in LR state diagrams
where a node is simultaneously the source of one back-edge and the destination
of another, the source exit cell showed `├` (a T-junction that visually reads
as a line piercing the box bottom border) instead of the correct `┴` (the
standard perimeter exit stub). The fix extends the `back_edge_path_joins`
stamping guard in the renderer to recognise this specific collision pattern and
overwrite with `┴`. 2 corpus snapshots improved (A), 0 regressions (C). See
`crates/mermaid-text/CHANGELOG.md §0.27.2` for full root-cause details.

## [1.34.19] — 2026-04-28

### Changed — mermaid-text 0.27.1 (test-infra bump)

Bumped `mermaid-text` dependency to 0.27.1. This release ships pure test
infrastructure — no renderer behaviour changes. A 51-source, 102-snapshot
regression corpus now guards the routing-attach code path before the
forthcoming B3/B9/B12 deferred fixes (Phase 3). See
`crates/mermaid-text/CHANGELOG.md §0.27.1` for the full harness description.

## [1.34.18] — 2026-04-28

### Changed — mermaid-text 0.27.0

Bumped `mermaid-text` dependency to 0.27.0. Four rendering bug-fixes:
gitGraph arc connectors (`╭─╮`), ER inline attribute syntax, ER spine
column leak, and LR flowchart label placement on vertical-dominant routes.
See `crates/mermaid-text/CHANGELOG.md` for full details.

## [1.34.17] — 2026-04-27

### Added — Distribution + scriptability

- **Pre-built binaries via GitHub Actions release pipeline** — `.github/workflows/release.yml`
  triggers on `v[0-9]*.[0-9]*.[0-9]*` tag pushes and produces signed tarballs/zips for 6
  targets (Linux x86_64 / ARM64 / musl, macOS Intel / Apple Silicon, Windows x86_64) attached
  to the corresponding GitHub Release with SHA256 checksums. macOS binaries currently ship
  unsigned (Apple notarization stub documented in the workflow header for future enable).
  Closes the biggest distribution gap vs `cargo install` only.

- **Stdin support** — `cat foo.md | markdown-reader` opens piped markdown in the TUI. The
  tab is named `<stdin>`. Stdin tabs are not persisted to the session.

- **`--section <NAME>`** — extract a heading section (case-insensitive substring match,
  body extends to the next same-or-higher-level heading) and print to stdout. No TUI.
  Exit code 1 on no match. Mirrors the `--export-html` and `--check-links` early-return
  CLI pattern.

### Changed — README marketing repositioning

- New elevator pitch leading with the actual differentiators (hybrid live-preview editing,
  inline Mermaid diagrams, LaTeX math).
- New "vs other terminal markdown tools" comparison table (vs `treemd`, `glow`, `bat`).
- GIF placeholder added (`docs/assets/demo.gif`) with recording instructions in an HTML
  comment — replace with an actual screen capture for a 10x readability win.
- New "Pre-built binaries" subsection at the top of Installation with one-line download
  commands per platform.
- New "Stdin support" + "Section extraction" CLI subsections.

## [1.34.16] — 2026-04-27

### Changed

- **`mermaid-text` 0.26.0** — render polish: edge labels on multi-segment
  routes now sit at the midpoint of the longest horizontal segment;
  `classDef DEFAULT` now correctly serves as a base class merged into
  every other class; anonymous `<<choice>>` labels are now hidden in
  state diagrams. Three independent bugfixes in one release. See
  `crates/mermaid-text/CHANGELOG.md` for full details.

## [1.34.15] — 2026-04-27

### Changed

- **`mermaid-text` 0.25.0** — shape variants polish (Phase 2): stadium paren
  leak fixed; cylinder T-junction divider replaced with an interior lip;
  hexagon gains slanted corners; parallelogram slant is consistent on all four
  corners; `[\text\]` (backslash parallelogram) and `[\text/]` (inverted
  trapezoid) are now parsed and rendered. See
  `crates/mermaid-text/CHANGELOG.md` for full details.

## [1.34.14] — 2026-04-27

### Changed

- **`mermaid-text` 0.24.0** — shape rendering polish: circle labels no longer
  show spurious `( )` delimiters; rhombus/diamond nodes now render with `╱` / `╲`
  diagonal corners instead of a rectangle with `◇` markers. See
  `crates/mermaid-text/CHANGELOG.md` for full details.

## [1.34.13] — 2026-04-27

### Added

- **Link validator (`--check-links`)** — new CLI subcommand that walks a
  directory recursively, parses every `.md` file with `pulldown-cmark`, and
  validates all internal links:

  - Same-file anchors (`#heading`) are checked against the file's actual
    headings using the same slugification function (`heading_to_anchor`) as the
    TUI renderer — no risk of slug-mismatch false positives.
  - Cross-file links (`./other.md`) are checked for file existence.
  - Cross-file anchors (`./other.md#section`) check file existence AND anchor
    presence in the target file.

  External `http(s)://` links are skipped by default. Passing `--check-external`
  prints a notice ("not yet implemented") and continues with internal-only
  validation — the flag is present and validated by clap but no HTTP client
  requests are made. `mailto:`, `ftp://`, and other non-http schemes are silently
  ignored.

  Output format (one line per broken link, grep-friendly):

  ```
  guide.md:
    line 42: broken anchor #nonexistent  [#nonexistent]
    line 87: missing file ./does-not-exist.md  [./does-not-exist.md]

  1 broken link(s) across 1 file(s) (7 .md files scanned in 0.01s).
  ```

  Exit codes: `0` — all links valid; `1` — at least one broken link. The TUI
  is never launched when `--check-links` is present.

  Directory traversal uses the `ignore` crate (already a dependency), so
  `.gitignore` rules and hidden directories are respected automatically.

## [1.34.12] — 2026-04-27

### Added

- **Outline / heading navigator (`o`)** — press `o` in the viewer to open a
  popup listing every heading in the current document. Headings are shown in
  document order, indented by level (`# H1`, `  ## H2`, `    ### H3`, …).
  Navigate with `j`/`k` or the arrow keys; press `Enter` to jump to that
  heading (centred in the viewport); press `Esc`, `q`, or `o` again to
  dismiss. The popup is zero-layout-impact — it floats over the existing
  viewer, matching the existing link-picker (`f`) and tab-picker (`T`) UX.
  Documents with no headings show a "no headings in this document" placeholder
  row instead of opening an empty popup.
  `HeadingAnchor` and `AbsoluteAnchor` were extended with a `level: u8` field
  so the outline picker can display and indent by heading level.

## [1.34.11] — 2026-04-27

### Changed

- **`mermaid-text` bumped to 0.23.0**. `erDiagram` now uses a multi-row grid
  layout when the diagram is too wide for the terminal budget (`max_width`).
  Entities wrap into a `ceil(sqrt(n))`-column grid; cross-row relationships
  route via a right-margin spine column. Small diagrams (≤ 5 entities or those
  that fit the budget) render unchanged. See `mermaid-text` 0.23.0 CHANGELOG
  for the full Phase 3 description and known limitations.

## [1.34.10] — 2026-04-27

### Added

- **HTML export** — render any markdown file to a self-contained HTML document
  with `--export-html <file>` (write to stdout or `--output <path>`). No TUI
  is launched; the output is ready to open in a browser or share as a file.

  Markdown features that round-trip through the export:
  - Paragraphs, headings (h1–h6), and horizontal rules
  - Ordered and unordered lists, including task-list checkboxes
  - Tables with borders and alternating row shading
  - Fenced code blocks with per-language syntax highlighting (syntect,
    inline `<span style="…">` — no external JS)
  - Mermaid diagram blocks rendered as Unicode text art wrapped in
    `<pre class="mermaid-text">` — no Mermaid.js or browser dependency
  - Inline math (`$…$`) and display math (`$$…$$`) converted to Unicode
    via the existing `latex_to_unicode` converter, wrapped in `<span
    class="math">` and `<div class="math">` respectively
  - Strikethrough, blockquotes, inline code, images, and hyperlinks

  The active TUI theme determines the syntect colour palette so code blocks
  look consistent with what the user sees in the viewer.

## [1.34.9] — 2026-04-27

### Added

- **`timeline` diagram type** rendered in the markdown viewer via the
  `mermaid-text` workspace dependency bump to 0.22.0. Timeline diagrams now
  render as a vertical bullet-on-a-wire flow with section headers, aligned
  period labels, and colon-separated events per period — instead of falling back
  to an error. Phase 1 limitations: `&` relationship links and custom themes are
  silently ignored; see `mermaid-text` 0.22.0 CHANGELOG for the full limitations
  list.

- **`gitGraph` diagram type** rendered in the markdown viewer via the
  `mermaid-text` workspace dependency bump to 0.21.0. Git commit graphs now
  render as lane-based Unicode text diagrams with one branch per vertical column,
  commits flowing top-to-bottom, fork/merge arcs using `╭╮╰╯─│` box-drawing
  characters, and commit ids + tags printed to the right — instead of falling
  back to an error. Phase 1 limitations: direction modifiers, extended commit
  types (`REVERSE`/`HIGHLIGHT`), and custom themes are silently ignored; see
  `mermaid-text` 0.21.0 CHANGELOG for the full limitations list.

- **`gantt` diagram type** rendered in the markdown viewer via the
  `mermaid-text` workspace dependency bump to 0.20.0. Project Gantt charts now
  render as Unicode horizontal bar charts with a date axis, section headings,
  task bars scaled to the column budget, and `[start → end, Nd]` annotations —
  instead of falling back to an error. Phase 1 limitations: status tags,
  excludes, and milestones are silently ignored; see `mermaid-text` 0.20.0
  CHANGELOG for the full limitations list.

## [1.34.6] — 2026-04-27

### Fixed

- **TB/BT sibling subgraph horizontal collision** (`mermaid-text` 0.19.1).
  `flowchart TB` diagrams where one subgraph had a wide node and the adjacent
  sibling subgraph had narrow nodes could produce overlapping border boxes in
  the native layout backend. Fixed via the `mermaid-text` workspace dep bump
  to 0.19.1 (bug B7).

## [1.34.5] — 2026-04-27

### Added

- **`journey` diagram type** rendered in the markdown viewer via the
  `mermaid-text` workspace dependency bump to 0.19.0. User-journey diagrams
  (`journey … section … task: score: actor`) now render as a section/task
  tree with star-bar satisfaction scores instead of falling back to an error.

## [Unreleased] — 1.34.4

### Fixed — Hybrid mode now recognises readline-style `Alt+f` / `Alt+b` / `Alt+d`

Diagnosed via `cargo run --example key_debug`: macOS Terminal and iTerm2
with "Use Option as Meta" enabled send Option+Right as `Char('f') + ALT`
and Option+Left as `Char('b') + ALT` — mirroring GNU readline's
`forward-word` / `backward-word` bindings. They never send `Right + ALT`
or `Left + ALT`, which is what 1.34.1 was matching.

The 1.34.1 catch-all `Char(_) if alt` arm swallowed those events
silently, so Option-modified arrow keys did nothing in hybrid mode.

Added explicit arms before the catch-all:
- `Alt+f` → move word right
- `Alt+b` → move word left
- `Alt+d` → delete word forward (matches readline `kill-word`)

`Alt+Backspace` already worked because `KeyCode::Backspace` carries the
modifier directly. The new arms cover the readline `Char + ALT` pattern.

## [1.34.3] — 2026-04-27

### Added — Ctrl+Left/Right as terminal-independent word jump in hybrid mode

`Ctrl+Left` / `Ctrl+Right` now jump by word in hybrid mode, matching the
VS Code / browser / GitHub convention. Crossterm reports `CONTROL` reliably
on every terminal, so this works regardless of Option-key configuration.
Use it as the always-on fallback when Option-modifier reporting isn't set
up in your terminal preferences.

### Added — `cargo run --example key_debug` for diagnosing terminal modifier reporting

A tiny standalone tool that prints the `KeyCode` and `KeyModifiers`
crossterm receives for every keystroke. Useful when "Option doesn't word-jump"
or similar — run it, press the keys in question, and see exactly which
modifier flags (or none) the terminal forwards. Press Ctrl+C / Ctrl+D to exit.

## [1.34.2] — 2026-04-27

### Fixed — Hybrid mode now recognises Option as `META` modifier too

Some terminals (notably iTerm2 with certain key profiles, plus Ghostty and
Wezterm in some configurations) tag macOS Option as `KeyModifiers::META`
rather than `KeyModifiers::ALT`. The 1.34.1 keymap only checked `ALT`, so
Option-modified arrows fell through to the plain-character path and the
cursor moved one column instead of jumping by word.

The `alt` predicate in `dispatch_hybrid_key` now matches either flag, so
Option works consistently regardless of which constant the terminal
chooses to send. No matching change is needed for `cmd` (terminals that
forward Cmd at all use `SUPER` uniformly).

If Option still doesn't trigger word jumps after this update, the terminal
is sending the raw Esc-prefixed legacy sequence (`Esc b` / `Esc f`) instead
of a modified key event. Enable "Use Option as Meta" in your terminal's
keyboard preferences to switch it to the modified-key path.

## [1.34.1] — 2026-04-27

### Added — Hybrid mode word-, line-, and document-level navigation shortcuts

Hybrid mode now understands the macOS Option / Command modifiers and the
Unix-style Ctrl shortcuts most editors use, so navigation feels native
instead of one-character-at-a-time.

**Motion:**
- `Option + Left` / `Option + Right` — jump one word back / forward.
- `Cmd + Left` / `Cmd + Right` — jump to line start / end.
- `Cmd + Up` / `Cmd + Down` — jump to document start / end.
- `Ctrl + A` / `Ctrl + E` — line start / end (works over SSH and inside
  terminals that swallow Cmd).

**Editing:**
- `Option + Backspace` / `Ctrl + W` — delete the previous word.
- `Option + Delete` — delete the next word.
- `Cmd + Backspace` / `Ctrl + U` — delete to line start.
- `Ctrl + K` — delete to line end.

Modifier-bearing `Char` events no longer fall through to the default
"insert this letter literally" arm — chord shortcuts that don't match a
binding are now silently dropped instead of injecting stray letters.

7 new tests in `ui::hybrid_editor::tests` cover word navigation in both
directions, mid-word entry, the three deletion helpers, and the
document-start/end jumps. 377 tests total (was 370).

## [1.34.0] — 2026-04-27

### Fixed — Hybrid mode block-level reveal now operates per structural element

**Bug discovery:** `MdRenderer` was emitting a single `DocBlock::Text` for the
entire document whenever the content contained no mermaid fences or tables.
Only `TagEnd::Table` and `TagEnd::CodeBlock` (mermaid path) called
`flush_text_block()` to start a new block; every heading, paragraph, list, and
blockquote accumulated into one giant text run. In hybrid mode the "active block"
was therefore always the whole document, so entering `i` revealed the entire file
as raw markdown source — defeating the purpose of block-level reveal.

**Renderer change (`src/markdown/renderer.rs`):** added `flush_text_block()` calls
in `MdRenderer::end_tag` for the following arms (after the existing
`push_blank_line()`, preserving the blank-line-in-block ordering that the mermaid
path already used):

- `TagEnd::Heading(_)` — every heading is its own block.
- `TagEnd::Paragraph` — every paragraph is its own block.
- `TagEnd::List(_)` — only when the outermost list closes (`list_depth == 0` after
  decrement). Nested list closes do NOT flush, keeping nested lists in a single block.
- `TagEnd::BlockQuote(_)` — every blockquote is its own block.
- `TagEnd::CodeBlock` (non-mermaid path) — each fenced code block is its own block;
  the mermaid path already flushed via `emit_mermaid_block`.

Also guarded `Tag::CodeBlock`'s `flush_line()` call with
`if !self.current_spans.is_empty()` to prevent an unconditional empty-line push
from creating a spurious zero-length `DocBlock::Text` whenever a paragraph
immediately precedes a code block (the empty line leaked into the pending buffer
between the paragraph flush and the mermaid emit).

**Test updates:**
- `renderer::tests::source_lines_map_paragraph_correctly` — rewritten to locate
  heading and paragraph in their own separate blocks (was finding both in one block).
- `renderer::tests::text_before_code_block` — rewritten to find intro paragraph and
  code block in separate blocks (was asserting they shared one block).
- `hybrid_editor::tests::type_mermaid_fence_splits_text_block` — updated initial
  block-count assertion from `== 1` to `>= 2` (two paragraphs now produce two blocks).

**New tests (3):**
- `heading_emits_own_text_block` — two headings produce at least 2 Text blocks with
  contiguity invariant verified.
- `paragraph_and_heading_split_into_separate_blocks` — paragraph + heading + paragraph
  yield at least 3 separate blocks in distinct positions.
- `nested_list_stays_in_single_block` — a nested list with parent and child items
  produces exactly 1 Text block.

**Hybrid-mode UX impact:** with per-element granularity, pressing `i` in hybrid mode
now reveals only the heading, paragraph, list, blockquote, or code block under the
cursor as raw markdown — the rest of the document remains rendered. This is the
intended block-level reveal behaviour the hybrid mode was designed to provide.

## [1.33.3] — 2026-04-27

### Fixed — Hybrid mode cursor lands inside the gutter when line numbers are on

The terminal cursor placement in hybrid mode was computing
`abs_x = inner.x + visual_col`, ignoring the line-number gutter offset.
With `show_line_numbers = true` (a popular setting) the cursor sat on top
of the gutter digits instead of inside the text column, and every typed
character appeared to fire one column too far left. The cursor now adds
`gutter_width` after `inner.x` so it lines up with the rendered text
exactly. The gutter-width computation is hoisted out of the
`effective_width` arm so both consumers share a single source of truth.

## [1.33.2] — 2026-04-27

### Fixed — Active block raw text now uses the theme's primary text colour

The hybrid active block's raw render emitted unstyled `Span::raw(slice)`,
so the text inherited whatever default foreground the user's terminal had
configured. On terminals with a coloured default fg (classic green-on-black
schemes, certain light themes) the active-block text appeared in a colour
unrelated to the active markdown-reader theme — sometimes nearly unreadable
against the theme's background. The raw render now explicitly anchors to
`tokens.text.primary`, matching how all other rendered blocks present body
text.

Also adds 3 new regression tests pinning the
`hybrid.source[active_block.range]` slice contents after `insert_char` —
including the apply_edit "insert-at-block-start" UX corner case where the
character is attributed to the previous (formatted) block, which can read
as "nothing happened" until the cursor leaves and the cached layout
re-parses.

## [1.33.1] — 2026-04-27

### Fixed — Hybrid mode shows ex-command line in the status bar

Typing `:` in hybrid mode opens an ex-command buffer (`:w` / `:wq` / `:q` /
`:q!`) but provided no on-screen feedback — users were typing blind and had
no way to confirm the command-line had even opened. The status bar now
shows the live `:cmd` text (and any pending status message such as
"unsaved changes — use :q! to discard") in place of the generic hint
strip while the buffer is open. Mirrors the legacy fullscreen editor's
footer.

## [1.33.0] — 2026-04-27

### Added — Hybrid live-preview editing sub-phase 9 (i becomes hybrid by default — project complete)

**This release concludes the 9-sub-phase Hybrid Live-Preview Markdown Editing project.**

#### Binding swap

`i` now opens hybrid live-preview mode (`Focus::HybridEditor`); `I` is now the
escape hatch to the legacy fullscreen edtui (`Focus::Editor`).  Previously the
bindings were reversed.

#### Config opt-out

Users who want the pre-1.33.0 behaviour while filing regressions can add one
line to `config.toml`:

```toml
use_hybrid_by_default = false
```

With this flag set, `i` reverts to fullscreen edtui and `I` enters hybrid mode.
The flag is expected to be removed in a future release once hybrid mode proves
stable across all workflows.

#### What is hybrid mode?

The viewer keeps drawing all blocks fully formatted.  The block the cursor
lives in renders as raw markdown source (the "active block reveal").  Editing
in text blocks is fully functional including undo/redo.  Tables open in a
dedicated table editor.  Mermaid blocks show as raw source while the cursor is
inside them and re-render the diagram on cursor leave.  Save/quit use the same
`:w` / `:wq` / `:q` / `:q!` commands as the fullscreen editor.

#### Tests

3 new tests (total was 952, now 957 including the 2 new config tests):
- `i_keybinding_enters_hybrid_mode_by_default`
- `capital_i_keybinding_enters_fullscreen_edit_by_default`
- `keybindings_revert_when_use_hybrid_by_default_is_false`
- `use_hybrid_by_default_roundtrip_false`
- `use_hybrid_by_default_missing_field_defaults_to_true`

## [1.32.3] — 2026-04-24

### Fixed — Mermaid byte-range covers full fenced region (hybrid-mode prerequisite)

The byte-range fixup pass in `MdRenderer` was assigning mermaid blocks a range
that covered only the opening fence line (```` ```mermaid\n ````); the diagram
content and closing fence ended up attributed to the next text block. In
hybrid editing mode this caused the active mermaid raw view to show only the
opening fence — confusing for users about to land on `i`/`I` becoming the
default in sub-phase 9.

Root cause: `current_source_line` was not advanced past the closing fence
before the trailing `push_blank_line()` in `emit_mermaid_block`, so the next
text block's `source_lines[0]` pinned its `source_byte_start` *inside* the
fence. The contiguity-fixup pass then trimmed mermaid's `source_byte_end`
back to that wrong position.

Fix: in `TagEnd::CodeBlock`, advance `current_source_line` to the line *after*
the closing fence (using the End event's `span.end`). Also harden the
fixup-pass fallback so a `source_lines` index past the boundaries table
resolves to `content.len()` (handles mermaid-as-last-block + EOF cases)
rather than collapsing to 0.

2 new regression tests in `markdown::renderer::tests`:
- `mermaid_byte_range_covers_full_fence_with_trailing_paragraph`
- `mermaid_byte_range_covers_full_fence_when_last_block`

The existing `active_mermaid_renders_raw_when_cursor_inside` assertion is
upgraded to require the closing fence in the raw slice (was previously
lenient about it given the known limitation).

361 unit tests (was 359) + 450 integration tests pass. Clippy clean.

## [1.32.2] — 2026-04-24

### Added — Hybrid live-preview editing sub-phase 8 (active mermaid investigation + tests)

Investigation and test coverage for mermaid blocks in hybrid mode. Key findings:

**The active-block branch in `draw.rs` already handles mermaid blocks** — the
`is_active_block` path calls `doc_block.source_byte_range()` and renders the
raw source slice without branching on the `DocBlock` variant. No code change was
needed for the raw-render path itself.

**Critical finding — mermaid byte-range limitation**: the existing byte-range
fixup pass in the renderer assigns mermaid blocks a range that covers only the
opening fence line (```` ```mermaid\n ````), not the full fenced block. The
diagram content and closing fence land in the next text block. This means:
- The active raw render shows only the opening fence, not the diagram content.
- `reparse_and_splice_block` on leave re-parses an incomplete slice.

This is a known limitation of the current contiguous byte-range assignment
strategy (each block's end = next block's start; the blank line emitted by
`emit_mermaid_block` pins the next block's start inside the fence). It is
documented in the test module and tracked for a targeted fix in a future sub-phase.

**Cache-key stability confirmed**: `MermaidBlockId` is `hash(source_field)` where
`source_field` is the content between fences, populated once at parse time and NOT
mutated by `apply_edit` (only byte-range fields shift). An enter + leave without
edit round-trip preserves the id → `ensure_queued` hits the cache → no spurious
async re-render. This is the key performance guarantee.

**4 new tests** in `src/ui/hybrid_editor.rs` under `// Sub-phase 8`:
- `active_mermaid_renders_raw_when_cursor_inside` — cursor inside mermaid block
  sets `active_block.index == mermaid_idx`; raw slice starts with the fence.
- `mermaid_cursor_leave_with_unchanged_source_keeps_id_and_cache` — full re-parse
  of unchanged source yields identical `MermaidBlockId` (cache preserved).
- `mermaid_cursor_leave_triggers_reparse_with_new_id` — modified diagram content
  yields a different `MermaidBlockId` (cache miss → re-render queued).
- `cursor_inside_mermaid_block_byte_to_visual_works` — `byte_to_visual_raw`
  returns correct `(row, col)` for bytes inside the mermaid block's range.
- `editing_inside_active_mermaid_extends_byte_range` — `apply_edit` inside a
  mermaid block extends `source_byte_end` by 1 and shifts subsequent blocks.

359 tests pass (+4 new). Clippy + fmt clean.

Sub-phase 9 (`i`/`I` swap — hybrid becomes default) is next.

## [1.32.1] - 2026-04-27

### Added — Hybrid live-preview editing sub-phase 7 (active tables)

Tables now reveal raw markdown when the cursor enters them. Move
cursor outside, the box rendering returns. The agent discovered
that sub-phase 5's active-block branch in `draw.rs` was already
fully generic over `DocBlock` variants — tables were rendering
raw on cursor-enter without any specific handling. The actual
sub-phase 7 deliverable became:

- New `DocBlock::source_byte_range() -> (usize, usize)` accessor
  that consolidates the repeated three-arm match pattern. **Net
  -28 lines in `draw.rs`** by replacing two duplicated match
  blocks with single calls.
- 4 new tests pinning the table-specific behavior: raw rendering
  when cursor inside, box restored on leave, cursor positioning
  via `byte_to_visual_raw` works for tables, editing inside
  active table extends byte range and shifts subsequent blocks.

945 tests pass (+5). Clippy + fmt clean.

Sub-phase 8 (active mermaid with deferred re-render on leave) is
next, then sub-phase 9 swaps `i`/`I` to make hybrid the default.

## [1.32.0] - 2026-04-27

### Added — Hybrid live-preview editing sub-phase 6 (HEADLINE: editing in active text blocks)

**The headline ship.** Press `I` on a markdown file to enter
hybrid mode — type into paragraphs, headings, lists, blockquotes,
fenced code blocks. Characters insert in real time inside the
active block (which displays as raw markdown). Press `Down` (or
any cursor-move that crosses a block boundary) and the just-left
block re-parses via pulldown-cmark and snaps to its formatted
version: `**word**` becomes bold, `# Title` becomes a styled
heading with the bar prefix, `- item` becomes a list bullet.

The user perceives the cursor-leave as the discrete "compile"
event. The active block always shows raw text; the rest of the
doc always shows formatted. This is exactly the Obsidian Live
Preview model the design pass committed to.

**Editing keys** (in the normal mode of `Focus::HybridEditor`):
- Char input — inserts at cursor
- Backspace / Delete — removes
- Enter — inserts `\n`
- Tab — inserts `\t`
- Cursor movement (sub-phase 5) — h/j/k/l, arrows, Page Up/Down,
  Home/End. Crossing a block boundary triggers re-parse + splice
  for the just-left block.

**Ex-commands** (after `:`):
- `:w` — full re-parse + write `hybrid.source` to disk; clears dirty.
- `:wq` — `:w` then exit hybrid mode.
- `:q` — exit if clean; refuse with status message if dirty.
- `:q!` — exit unconditionally, discarding edits.

**Implementation pipeline per keystroke** (text edit path):
1. `apply_edit` mutates `hybrid.source` + shifts every affected
   block's `source_byte_start/end` (sub-phase 2's bookkeeping).
2. edtui's `Lines` is rebuilt from `hybrid.source` (~50KB allocation
   for typical docs — acceptable, future optimization possible).
3. `recompute_active_block` runs.
4. Active block draws raw on next frame using its updated byte range
   — no re-parse yet.

**Cursor-leave path:**
1. After the key handler runs, `prev_active_block_index` (snapshotted
   before the key) is compared to the new `active_block.index`.
2. If different: `reparse_and_splice_block` runs on `prev_active_block_index`.
   - `render_block_from_slice(slice, byte_offset, palette, theme)` produces
     1+ replacement `DocBlock`s with absolute byte ranges.
   - `splice_blocks(prev_index..prev_index+1, replacement)` swaps them in,
     evicting orphaned cache entries, recomputing positions.
3. The just-left block re-renders formatted next frame.

**Save path:**
- `:w` runs `full_reparse` (rebuilds `view.rendered` from `hybrid.source`
  via `render_markdown` — eliminates any drift between incremental
  bookkeeping and pulldown-cmark's view) before writing the file.
- `apply_hybrid_saved` syncs `baseline = source` so `is_dirty()` correctly
  reflects "no unsaved changes."

16 new tests pin: char insert extends byte range, backspace at byte 0
no-op, backspace decrements ranges, enter splits paragraph on leave,
cursor-leave reparses block, double-newline splits paragraph,
save writes file + clears dirty, q-refuses-when-dirty, UTF-8-safe
editing, undo/redo via edtui (verified working).

940 tests pass (+10). Clippy + fmt clean.

The `i` keybinding is unchanged (still enters legacy fullscreen
edtui mode). Sub-phase 9 will swap them to make hybrid the default.

Sub-phase 7 (active tables) and 8 (active mermaid) are next —
each ~half-day. Then sub-phase 9 flips the default.

## [1.31.0] - 2026-04-27

### Added — Hybrid live-preview editing sub-phase 5 (active block reveal — the "wow")

**The visible payoff.** When the cursor enters a block in hybrid
mode, that block now reveals as raw markdown — `# Title` instead
of the bar-prefixed formatted heading, `**bold**` instead of bold
text, `[link](url)` instead of just "link". Other blocks keep
their formatted rendering. Move the cursor across a block boundary
and the just-left block re-formats while the new block reveals raw.

This is the "compile" event the user perceives — it makes the mode
feel like Obsidian's Live Preview.

Cursor movement keys (read-only — sub-phase 6 adds editing):

- `h` / `Left` — left
- `l` / `Right` — right
- `k` / `Up` — up
- `j` / `Down` — down
- `Page Up` / `Page Down` — page jumps
- `Home` / `End` — line start/end

All UTF-8-safe (snap to char boundaries).

Implementation:

- Active-block raw rendering inlined into the `markdown_view::draw`
  loop. We do NOT mutate `tab.view.rendered` — the formatted version
  stays cached. The draw loop checks `active_block.index` per
  iteration; when it matches, the block's `source_byte_start..end`
  slice is wrapped via `wrap_spans` and rendered as plain text.
- New `cursor_bridge::byte_to_visual_raw` helper for cursor
  positioning inside the raw-rendered active block (the cached
  `text_layouts` doesn't apply there — wraps the source slice
  directly).
- `recompute_active_block` runs on every cursor movement; it just
  updates the field — the draw loop next frame picks it up.
- Block-height re-accounting: when a block is active, its raw
  height (`wrap_spans(slice, inner_width).len()`) is used; inactive
  blocks use cached `DocBlock::height()`. Scroll math handles the
  delta naturally.

9 new tests pin: `recompute_active_block` updates on cursor move,
raw block height matches wrapped slice, `byte_to_visual_raw` round
trip, all four cursor moves (left/right/up/down) including
UTF-8 boundary respect, cursor crossing block boundaries.

930 tests pass (+9). Clippy + fmt clean.

Sub-phase 6 (editing) is next — the headline ship.

## [1.30.0] - 2026-04-27

### Added — Hybrid live-preview editing sub-phase 4 (`I` enters hybrid mode)

**First user-visible moment of the hybrid editing project.** Press
`I` (capital) on a markdown file to enter `Focus::HybridEditor`:
the viewer keeps drawing exactly as before (all blocks formatted),
but a real terminal cursor appears at the source byte position.
`:q` exits back to viewer mode. `i` (lowercase) continues to enter
the legacy fullscreen edtui editor, unchanged.

This sub-phase deliberately ships a minimal experience: no edits,
no cursor movement (that's sub-phase 5), no block reveal (also
sub-phase 5). The cursor materializes, blinks on the rendered
view, and `:q` is the only escape. The point is to establish the
focus, the cursor display, and the exit path without yet touching
editing semantics — proof that the foundation works before sub-phase
5 reveals the active block as raw source.

Implementation:
- New `Focus::HybridEditor` variant + dispatch through
  `handle_hybrid_key`.
- `enter_hybrid_mode` / `exit_hybrid_mode` in `app/file_ops.rs`
  mirror `enter_edit_mode` / `exit_edit_mode`. Cursor seeded from
  viewer's `cursor_line` / `cursor_col` via
  `cursor_bridge::visual_to_byte`.
- `handle_hybrid_key` routes Esc / `:` / command-line input. `:q`
  and `:q!` exit. All other keys are no-ops in this sub-phase.
- Cursor positioning at end of `markdown_view::draw`: edtui
  `(row, col)` → byte → `byte_to_visual` → terminal absolute
  coordinates → `f.set_cursor_position`. Returns `None` for cursor
  in mermaid/table blocks (sub-phases 5/8 handle).
- Status-bar shows "HYBRID" in this mode.

The `i` keybinding is unchanged — sub-phase 9 will swap them to
make hybrid the default.

6 new tests pin: initial cursor at byte 0, focus transitions,
keybinding routing for `i` vs `I`, no visual change to rendered
blocks.

921 tests pass (+6). Clippy + fmt clean.

## [1.29.3] - 2026-04-27

### Internal — Hybrid live-preview editing sub-phase 3 (render-block-from-slice + splice helpers)

Plumbing — no user-visible change. Provides the operations sub-phase
6 will use on cursor-leave to refresh just-edited blocks.

- `render_block_from_slice(slice, byte_offset_in_doc, palette, theme)`
  in `src/markdown/renderer.rs` — re-parses a single source slice and
  returns its replacement `DocBlock`(s) with byte ranges shifted from
  slice-local to absolute (so the returned blocks fit cleanly back
  into the document's byte-range space).
- `DocBlock::shift_byte_range(offset)` — small per-variant `match`
  that shifts both `source_byte_start`/`source_byte_end` by the
  delta. Exhaustive (no wildcard) so future variants force a compile
  error here.
- `MarkdownViewState::splice_blocks(range, replacement)` — replaces
  a block range, evicts cache entries (`text_layouts`,
  `table_layouts`) for removed ids that no surviving block uses,
  then calls `recompute_positions` to refresh `total_lines` /
  `block_starts` / etc. Mermaid block heights live in their own
  `cell_height: Cell<u32>` and resync via `update_mermaid_heights`
  on the next draw frame — no eviction needed there.

9 new unit tests pin: single-paragraph slice → 1 block, split
input → multiple blocks, byte ranges absolute after shift, mermaid
slice → `DocBlock::Mermaid`, splice replaces range, splice evicts
text-cache for removed-only ids, splice preserves cache for
unmodified blocks, splice recomputes positions, splice evicts
table-cache.

915 tests pass (+9). Clippy + fmt clean.

## [1.29.2] - 2026-04-27

### Internal — Hybrid live-preview editing sub-phase 2 (source buffer + apply_edit)

Plumbing — no user-visible change. Builds on sub-phase 1's data
model.

- New module `src/ui/hybrid_editor.rs` with `HybridState` struct
  (10 fields: editor_state, source, baseline, line_boundaries,
  active_block, command_line, status_message, close_after_save).
  Owns the canonical `source: String` buffer for hybrid mode plus
  edtui's `EditorState` as the text-editing primitive.
- `Tab::hybrid: Option<HybridState>` field added (initialized
  `None` in `open_or_focus`; sub-phase 4 will populate it on mode
  entry).
- `HybridState::apply_edit(blocks, byte_offset, deleted, inserted)`
  — mutates the source, rebuilds `line_boundaries`, shifts every
  affected block's `source_byte_start`/`source_byte_end` by the
  byte delta. Does NOT re-parse anything (sub-phase 6's job).
  Two non-obvious edge cases the tests caught:
  - "Before" check is strict (`<`, not `<=`) — `end == byte_offset`
    is insert-at-block-end, handled by "inside" case.
  - Pure insertions at block boundaries get a `defer_to_after`
    guard so the insertion lands in block N (where the user typed)
    rather than ambiguously in N or N+1.

8 new tests pin: in-block insert, doc-start insert, in-block delete,
insert-at-block-end stays in block, contiguity invariant after
arbitrary edit sequence, line_boundaries rebuild, line_delta math,
UTF-8 boundary panic.

906 tests pass (+8). Clippy + fmt clean.

## [1.29.1] - 2026-04-27

### Internal — Hybrid live-preview editing sub-phase 1 (foundation)

Pure plumbing — no user-visible change. Sets up the data model that
sub-phases 2-9 build on:

- Every `DocBlock` variant (`Text`, `Table`, `Mermaid`) now carries
  `source_byte_start: u32, source_byte_end: u32`. A post-render
  fixup pass guarantees the byte-range coverage is total and
  contiguous (every byte in `0..source.len()` belongs to exactly
  one block, no gaps, no overlaps). This invariant is load-bearing
  for the cursor-byte-offset → block-index lookup that sub-phase 4
  introduces.
- `TextBlockId` derivation switched from
  `hash(source_lines, lines.len())` to
  `hash(rendered_text_content, lines.len())`. The new derivation is
  stable across source-line-number shifts, which means an early
  edit no longer invalidates every downstream block's cache entry.
  The wrap layout cache only depends on rendered content + width,
  not on which absolute source line content originated from.
- New module `src/markdown/cursor_bridge.rs` with three pure
  functions: `byte_offset_to_block`, `byte_to_visual`,
  `visual_to_byte`. Translate between source byte offsets and
  visual (row, col) coordinates using the existing
  `WrappedTextLayout` cache. Foundation for hybrid mode's cursor
  positioning.

7 new unit tests pin the invariants (contiguous coverage,
round-trip byte↔visual, id stable under source-line-number shift,
id changes under content change).

898 tests pass (+7), clippy + fmt clean.

## [1.29.0] - 2026-04-24

### Changed

- **Bumped `mermaid-text` from 0.17.0 → 0.18.0.** Three ROADMAP
  polish features:
  - **Pie chart slice colours** — per-slice 24-bit ANSI colour from
    a 12-entry colorblind-safe palette in colour mode. Mono and
    ASCII modes byte-identical.
  - **Wider fork/join bars** — UML `<<fork>>` / `<<join>>` bars
    now render as 3-cell-thick `█` rectangles instead of single-cell
    `━`/`┃`. Matches Mermaid's SVG visual weight.
  - **`click` directive + OSC 8 hyperlinks** — Mermaid's
    `click NodeId "url"` now parses (flowchart + state diagrams).
    Node labels with a click target emit OSC 8 escape sequences,
    making them clickable in iTerm2, kitty, WezTerm, foot, etc.
    Charts without `click` produce byte-identical output via fast path.

## [1.28.0] - 2026-04-24

### Changed

- Bumped `mermaid-text` dependency to `0.17.0`. **The default layout backend
  is now Sugiyama** — all flowchart, state diagram, and subgraph rendering uses
  ascii-dag's crossing-minimisation and Brandes-Köpf coordinate assignment
  automatically. The `--sugiyama` flag and
  `RenderOptions { backend: LayoutBackend::Sugiyama, .. }` are now no-ops
  (the default already selects Sugiyama). To revert to the pre-0.17.0 layered
  layout, set `backend: LayoutBackend::Native` in library code.
  See `crates/mermaid-text/CHANGELOG.md` for the full sub-phase 5 triage report
  and migration guide.

## [1.27.4] - 2026-04-24

### Changed

- Bumped `mermaid-text` dependency to `0.16.8`. The Sugiyama opt-in backend
  (`--sugiyama`) now respects per-subgraph `direction` overrides, implementing
  the Supervisor pattern (`graph LR; subgraph X; direction TB; ...`) correctly.
  Previously the Sugiyama backend ignored direction overrides entirely; members
  of an override subgraph now flow along the declared axis (e.g. top-down for
  `direction TB` inside an LR graph). The default `Native` backend is unchanged.

## [1.27.3] - 2026-04-24

### Changed

- Bumped `mermaid-text` dependency to `0.16.7`. The Sugiyama opt-in
  backend (`--sugiyama`) now widens inter-layer gaps for parallel-edge
  groups, matching the native backend's 0.12.0 label-spacing behavior.
  Diagrams like CI/CD pipelines with multiple labeled transitions to the
  same target node now render with non-overlapping labels under
  `--sugiyama`. The default backend (`Native`) is unchanged.

## [1.27.2] - 2026-04-24

### Changed

- Bumped `mermaid-text` dependency to `0.16.6`. The Sugiyama opt-in
  backend (`--sugiyama`) now passes subgraph cluster membership to
  ascii-dag's native cluster API, improving layer assignment for
  diagrams with named subgraphs. The default backend (`Native`) is
  unchanged — all existing rendered output is byte-identical.

## [1.27.1] - 2026-04-24

### Fixed

- **`--version` flag now works.** clap's derive macro doesn't auto-enable
  `--version`; it needs `#[command(version)]` on the `Cli` struct.
  Without this, `markdown-reader --version` errored with
  "unexpected argument '--version' found", leaving users with no
  way to verify which build is running. Trivial one-line fix.

## [1.27.0] - 2026-04-24

### Fixed

- **Text-mode overflow placeholder is now scroll-position-stable.** Previously
  the "diagram too wide" placeholder measured the diagram width *after* draining
  the prefix rows that had already scrolled off-screen. As the user scrolled past
  the widest rows the check would pass and fragments of the box-drawing diagram
  would appear instead of the placeholder. The fix: measure the full `Text`
  (all lines from the cache) before any clipping. The natural width is a
  property of the diagram, not of the visible window.

### Performance

- **Scrolling large text-mode mermaid diagrams no longer re-allocates per
  frame.** The styled `Text<'static>` for each `AsciiDiagram`, `SourceOnly`,
  and `Failed` entry is now cached inside the entry via a
  `RefCell<Option<Text<'static>>>` field. Subsequent render frames return a
  single `Text::clone()` instead of allocating one `String` + `Span` + `Line`
  per source line. The cache is invalidated automatically when
  `MermaidCache::clear()` drops the entry (theme change or mode switch); the
  next render rebuilds it under the new theme. The `Vec::drain` scroll
  mechanism is replaced with `Paragraph::scroll((y, 0))` so the cached
  `Text` is never mutated. Highlight is applied to a cloned copy only when
  the cursor or visual selection touches the block.

### Changed

- **`MermaidMode` default changed from `Auto` to `Text`.** Image mode is
  laggy on entry to the full-screen modal; text mode renders cleanly and is
  CPU-light. Works in tmux and SSH terminals without graphics protocol support.
  Existing config files with an explicit `mermaid_mode = "auto"` are
  unaffected — Serde reads the explicit value.

## [1.26.2] - 2026-04-24

### Changed

- **Bumped `mermaid-text` from 0.16.4 → 0.16.5.** Picks up audit
  Phase 3 (subgraph border + edge label cluster, B5+B8+B11):
  - **B8** edge labels no longer abut a subgraph's right wall
    (`│      beat│` artifact in the Supervisor chart gone).
  - **B11** wrapped multi-line edge labels stay inside the
    subgraph border (multi-line measurement + write bugs fixed).
  - **B5** cross-subgraph edge labels no longer overwrite the
    closing `╰─╯` of a subgraph (Pass B cell-level guard).

  Each shipped with a regression test pinning the symptom by name.
  Remaining audit work: B7 (subgraph crowding, separate design
  problem) and the deferred route-attach trio (B3+B9+B12).

## [1.26.1] - 2026-04-24

### Changed

- **Bumped `mermaid-text` from 0.16.3 → 0.16.4.** Picks up three
  fixes from the 2026-04-24 rendering audit:
  - **B1+B2 (parser, new feature):** inline-quoted edge labels now
    work for all three arrow styles (`A -- "x" --> B`,
    `A -. "x" .-> B`, `A == "x" ==> B`). Previously silently
    produced ghost nodes for dashed/thick variants.
  - **B4 (state self-loop):** self-loops on a node with other
    outgoing edges no longer deposit stray `┌┐ / ├┼ / ││` glyphs
    into adjacent box borders.
  - **B10 (edge labels vs corners):** edge labels no longer cling
    to route corner glyphs; the supervisor chart's `panics` label
    cleanly clears the `┼` junction.

  Each shipped with a regression test pinning the symptom by name.
  Audit bug B6 turned out to be the same root cause as B4 (no
  separate fix needed). The remaining audit bugs (B3, B5, B7, B8,
  B9, B11, B12) are still parked in the ROADMAP per the suggested
  attack order.

## [1.26.0] - 2026-04-24

### Internal — Palette → Tokens migration completed (Ship 2 follow-up D)

Caps the design-token migration arc. Every per-color field on
`MdRenderer` (14 of them: `h1`, `h2`, `h3`, `heading_other`,
`inline_code`, `code_fg`, `code_bg`, `code_border`, `link`,
`list_marker`, `task_marker`, `block_quote_fg`,
`block_quote_border`, `dim`) is gone — render methods read straight
from `self.tokens.<group>.<slot>`. The `MdRenderer` struct shrinks
by 14 fields and 14 init lines. Two `ui::markdown_view` helpers
(`gutter::draw`, `highlight::apply_block_highlight`) drop their
`palette: &Palette` parameter entirely — they only ever needed
1-3 specific token slots.

**App** now carries `tokens: Tokens` alongside the existing
`palette: Palette`. Both are re-derived in lockstep at the single
theme-change site (`key_handlers.rs`). `Palette` itself stays
intact (with `#[allow(dead_code)]` to suppress the now-mostly-unused
field warnings) — Ship 2 explicitly defers full `Palette` deletion
to a later round once nothing reads it. Some readers remain in
unmigrated paths (`status_bar`, `tab_bar`, popup widgets, file
tree).

**Subjective verdict on the migration arc:** the structural payoff
is real (14 cached struct fields gone, 2 functions take fewer
parameters, eventual `Palette` deletion now in sight). The
per-call-site clarity payoff is concentrated in a few specific
mappings — `tokens.surface.raised` revealing that code blocks,
popups, and status bar share a tier; `tokens.state.search_bg`
making the interaction-state grouping visible — rather than
spread evenly. The wins justified the effort.

842 tests pass, clippy + fmt clean.

## [1.25.0] - 2026-04-24

### Internal — centered-popup layout helpers consolidated (Ship 2 follow-up B)

`centered_rect` / `centered_pct` / `percent_rect` were duplicated
across 8 popup files (`help`, `link_picker`, `config_popup`,
`copy_menu`, `tab_picker`, `mermaid_modal`, `table_modal`,
`search_modal`). Consolidated into `src/ui/layout.rs` — one source
of truth for centered-popup math.

Three helpers, two with shared shape + one that diverges:

- **`centered_rect(width, height, area)`** — fixed cells, used by
  5 files (help, link_picker, config_popup, copy_menu, tab_picker).
  Byte-for-byte identical across all 5 — pure consolidation.
- **`centered_pct(w_pct, h_pct, area)`** — percentage with floor
  10×5, used by 2 files (mermaid_modal, table_modal). Identical.
- **`percent_rect(w_pct, h_pct, area)`** — percentage with floor
  20×4, used by search_modal only. Kept separate from
  `centered_pct` because the search modal needs more vertical
  space at small terminal sizes (load-bearing difference).

Net: ~65 lines of duplicated definitions deleted, 55 lines added
to one place.

Module location: `src/ui/layout.rs` (not `src/theme/layout.rs`)
because these are rect-math primitives, not theme tokens.
`theme::Spacing` answers "how many cells of padding"; `centered_rect`
answers "where does this popup go" — different layers.

### Internal — render_code_block migrated to Tokens (Ship 2 follow-up C)

First validation of the Ship 2 token-migration story. The renderer
now derives `Tokens` from the active theme alongside the existing
`Palette` reference, and `render_code_block` reads its three
relevant fields from semantic slots:

| Was (Palette) | Now (Tokens) |
|---|---|
| `palette.code_border` | `tokens.syntax.code_border` |
| `palette.code_fg` | `tokens.syntax.code_fg` |
| `palette.code_bg` | `tokens.surface.raised` ← non-obvious sourcing now visible |

The `surface.raised` rename is the standout win: a reviewer reading
`palette.code_bg` had no way to know that code blocks, popups, and
the status bar all share the same raised-surface tier — that
sourcing decision lived inside `From<Tokens> for Palette`. The
new name surfaces it at every call site.

Public API unchanged. Per-color cached struct fields stay in place
for now because `DisplayMath` and other render paths still read them;
finishing that migration is a follow-up.

842 tests pass, clippy + fmt clean.

## [1.24.1] - 2026-04-24

### Internal — spacing migration audit (Ship 2 follow-up A)

Audited every remaining `Constraint::Length(N)` site in `src/ui/`
against the `theme::Spacing` scale to confirm whether more
literal-N → `Spacing::*` migrations were possible. Result: **none.**
Every remaining literal is a runtime variable (centered-popup
heights/widths sized to fit content, tab-bar heights of 0/1
depending on tab presence, gutter widths scaling with line-count).
The five sites migrated in 1.24.0 were the complete scale-relevant
set.

Three content-policy sites (`help.rs`, `copy_menu.rs`,
`config_popup.rs`) gained a brief `// content-sized: …` comment
documenting *why* the literal is correct as a literal, so a future
contributor doesn't try to migrate them by mistake. Plus a
`cargo fmt` pass that fixed pre-existing style violations
introduced during Ship 2.

Confirmed observation worth following up: the `centered_rect` /
`centered_pct` / `percent_rect` helpers are duplicated across 8
files with the same shape. ROADMAP already tracks this as a
`theme::layout::centered_rect` consolidation.

## [1.24.0] - 2026-04-24

### Added — design tokens, ColorOps, Spacing scale (Ship 2)

Refactor of the theme system to introduce a semantic-token layer.
Behavior-preserving — every existing caller continues to read
`palette.foreground` etc. unchanged.

**`theme::Tokens`** is the new source of truth for each theme. Tokens
are nested into per-purpose sub-structs (`Surface`, `Text`, `State`,
`Accent`, `Syntax`, `Heading`, `Status`, `List`, `Table`, `Git`) so
`tokens.state.selection_bg` reads as "selection state, background"
rather than "row 8 of a 33-field flat struct". Each theme is now a
small `fn` in `theme::themes` listing its base hues + assignments.

**`theme::Palette`** is now auto-generated from `Tokens` via
`From<Tokens>`. The existing 33-field flat shape stays — every caller
already on `palette.<field>` continues to compile and behave
identically. The `From` impl is the migration boundary: forgetting a
field there fails to compile, so no Palette slot can ever be silently
uninitialised.

**`theme::ColorOps`** trait adds `lighten`/`darken`/`is_light` for
linear-RGB blending toward white/black. Hand-rolled in <30 lines (no
`palette` crate dep). Today's themes don't derive — every theme
ships a designer-chosen palette. Available for future themes,
user-customizable themes, or per-theme tweaks where derivation is
cleaner than a literal.

**`theme::Spacing`** enum (`Xs` `Sm` `Md` `Lg` `Xl` → `1 2 3 5 8`
cells, Fibonacci-ish jump set) with `From<Spacing> for Constraint`.
Five sites migrated as proof-of-use: outer status bar (`mod.rs`),
editor footer (`editor.rs`), search modal query/footer
(`search_modal.rs`). Remaining ~15 sites deferred to a follow-up.

### Added — new invariant tests

Two new theme-invariant tests run over all 8 themes:

- **`selection_bg_is_distinct_from_surfaces`** — derived selection
  background must be at least 3 luminance units (scaled 0-100) away
  from `surface.base` and `surface.raised`. Catches the original
  Solarized Light bug *automatically*: even if a future contributor
  hard-codes `selection_bg = surface.raised`, the test fires before
  the change ships.
- **`focus_is_visible_against_surface`** — focus ring colour must
  meet WCAG SC 1.4.11 (3:1 vs `surface.base`) — relaxed from text
  AA because focus is a decoration line, not text.

Plus 5 ColorOps unit tests (round-trip, identity at f=0, endpoints
at f=1, named-color passthrough, 50% midpoint) and 2 Spacing tests
(monotonic, `Into<Constraint>` correctness).

### Changed — Nord theme palette label/slot fixes

The Polar Night gradient labels were swapped from canonical (carryover
from 1.23.0): what was called "nord1" was actually canonical nord2,
"nord3" was canonical nord1, etc. Fixed labels to match
[Nord's official palette](https://www.nordtheme.com/docs/colors-and-palettes).
Selection background lifted from nord2 → nord3 (the most-elevated
Polar Night tier) to clear the new `selection_bg distinct from
surfaces` invariant — adjacent tiers measured Δ=1.7, perceptually
too close.

### Internal — file layout

`src/theme.rs` (~700 lines) split into a `src/theme/` directory:
`mod.rs` (Palette + Theme + From<Tokens>), `tokens.rs` (token types
+ derivation invariants), `themes.rs` (per-theme constructors),
`contrast.rs` (WCAG + ColorOps), `spacing.rs`. The split was
optional but justified — `themes.rs` is the file a contributor
visits when adding a new theme; it should not be buried inside the
type-definition file.

842 tests pass, clippy + fmt clean.

## [1.23.0] - 2026-04-24

### Added — theme contrast / palette-invariant audit (Ship 1)

New unit tests parameterised over all 8 themes catch two classes of
defects automatically; CI fails if any new theme (or palette tweak)
re-introduces them:

- **Highlight invisibility.** `selection_bg` and `current_match_bg`
  must differ from both `code_bg` and `background`. Three themes
  shipped with `selection_bg == code_bg` — cursor highlight inside
  code blocks was literally invisible (the 2026-04-24
  solarized_light report).
- **WCAG AA reading-text contrast (≥ 4.5:1).** Reading-text fg/bg
  pairs (foreground/background, code, selection, on-accent,
  search/current match, status bar) must meet AA. Decoration
  (borders, gutters) is excluded — thin strokes tolerate lower
  contrast and pinning them inflated rejections without visible
  win. Named colours (terminal-defined RGB) skip the check
  silently — only `Color::Rgb(...)` slots are asserted.

### Fixed — palette adjustments (visible win, no API change)

19 contrast misses + 3 selection collisions across 6 themes.
Adjustments stay within each theme's canonical palette where
possible (e.g. Solarized base01/base02, Gruvbox bg1/bg2/fg) and
fall back to true black/white only when the canonical palette
can't reach AA (typically text on a vivid accent colour).

- **Dracula:** `on_accent_fg` 248,248,242 → 40,42,54 (was 2.26:1
  on purple); `status_bar_fg` comment → foreground (was 3.03:1).
- **Solarized Dark:** `selection_bg` base02 → base01 (was identical
  to `code_bg`); `selection_fg` base1 → base3; `code_fg` base0 →
  base1 (was 4.11:1); `on_accent_fg` base1 → black (was 1.38:1
  on blue); `match_fg` base03 → black (was 3.26:1 on orange);
  `status_bar_fg` base01 → base1 (was 2.42:1).
- **Solarized Light:** `selection_bg` base2 → base1 (was identical
  to `code_bg`); `foreground` and `code_fg` base00 → base02 (were
  4.13:1 / 3.64:1 — Solarized's intentional "soft" contrast loses
  to AA in a TUI markdown reader); `on_accent_fg` base3 → black
  (was 3.41:1 on blue); `match_fg` base3 → black (was 2.98:1 on
  yellow); `status_bar_fg` base00 → base02; `selection_fg`
  base01 → base02.
- **Nord:** `match_fg` nord0 → black (was 3.05:1 on red);
  `status_bar_fg` nord2 → nord4 (was 1.36:1 — basically illegible).
- **Gruvbox Dark:** `match_fg` 40,40,40 → black (was 4.29:1, just
  under); `status_bar_fg` gray → fg (was 3.58:1).
- **Gruvbox Light:** `selection_bg` bg1 → bg2 (was identical to
  `code_bg`); `match_fg` bg → black (yellow 2.19:1, orange 3.41:1).

Solarized purists may note the foreground/code text is now darker
than spec — the original base00 ships sub-AA by design ("soft
reading"). For a TUI markdown reader, AA wins.

## [1.22.5] - 2026-04-24

### Changed

- **Bumped `mermaid-rs-renderer` from 0.2.1 → 0.2.2.** Picks up the
  state-diagram-v2 fix we reported as
  [1jehuang/mermaid-rs-renderer#67](https://github.com/1jehuang/mermaid-rs-renderer/issues/67)
  ("missing state names and clipped transition labels"). Image-mode
  state diagrams now keep state titles and accumulate descriptions
  correctly. Bonus fixes inherited from the upstream release:
  sequence-diagram `alt` frame geometry (no more layout panic on
  wide section labels), compact-flowchart label decorations, dotted
  edges visually distinct from solid, class diagram stereotypes
  rendered above (not as) members, class arrowheads no longer hidden
  under node boxes, empty-subgraph layout panic, non-ASCII hex color
  panics, and a new compact Gantt display mode.

## [1.22.4] - 2026-04-24

### Fixed — code-block ASCII art alignment

Pre-formatted multi-row text inside code blocks (e.g. the `┌──┐` /
`│ Build │` / `└──┘` chart in the README) was rendering with
top/bottom borders misaligned with the text row. Root cause: the
text-wrapping pass split each line at whitespace and rejoined words
with single spaces — fine for prose, wrong for ASCII art whose
multi-space gaps between adjacent boxes are load-bearing for
alignment. The middle row `│ Build │─────▸│ Test │─────▸│ Deploy │`
has no internal whitespace so its widths were preserved, but the
top row `┌───────┐      ┌──────┐      ┌────────┐` collapsed to
`┌───────┐ ┌──────┐ ┌────────┐`, leaving the second/third boxes
with their borders shifted left of their walls. Visual result: only
the first box (Build) appeared to have a proper outline; subsequent
boxes (Test, Deploy) looked like text-with-side-walls.

Fix: short-circuit `emit_wrapped_hard_line` when the input fits in
`max_width` — emit verbatim, no whitespace splitting. Word-splitting
still runs when the line would actually overflow.

## [1.22.3] - 2026-04-24

### Fixed — mermaid-text 0.16.3 source-attach (final form)

The 1.22.2 perpendicular-axis heuristic still over-anchored LR
layouts with vertical first steps (back-edges, mid-side attach
points in LR-with-internal-TB subgraphs). The new rule applies the
anchor only to TD/BT layouts whose route turns sideways at the
source — the only case where the cell would otherwise render as a
stub `─` adjacent to a horizontal box border. Supervisor-style
charts now render `││` cleanly (was `│┐`/`│┘` in 1.22.1 and 1.22.2).

### Docs

- **README static text examples regenerated.** The "Unicode" version
  of the Build/Test/Deploy ASCII-fallback example used `+---+`
  ASCII-style corners (a copy-paste leftover from the ASCII variant
  beneath it). Now uses proper `┌───┐`. The Sugiyama-backend
  dependency-graph example had stray vertical lines below the
  diagram from a stale render; regenerated against current code.

## [1.22.2] - 2026-04-22

### Fixed — mermaid-text 0.16.2 source-attach correction

The 1.22.1 release applied the source-attach anchor unconditionally,
which produced spurious corner glyphs (`┐ ┘ ┌ └`) on edges whose
first step already ran in the layout's natural flow direction —
breaking back-edges, multi-edge fan-outs, and LR layouts containing
internal TB subgraphs (Supervisor pattern). The 1.22.2 release
applies the anchor only when the route's first step is
*perpendicular* to the natural axis, restoring clean `│`/`─` for
parallel starts while keeping the corner anchor for true L-turns
out of source boxes. L-route bend now also prefers the target side
on cost ties, reducing crossings on dense graphs.

## [1.22.1] - 2026-04-23

### Fixed — mermaid-text 0.16.1 polish from real-doc testing

Reported on flowcharts and a sequence diagram in a user's
`personal_notes.md`:

- **Edge labels now honour `<br>`** the same way node labels do —
  `|"recommendations.getFeed,<br/>records event"|` no longer
  renders the literal `<br/>` inline. Surrounding quotes stripped
  too.
- **Sequence participant labels and message text** strip `<br>`
  to a single space (renderer is single-row in those positions —
  `\n` would break the layout). Notes still convert to `\n` since
  they have multi-line box support.
- **Edges crossing subgraph borders** show a proper junction glyph
  (`┴ ┬ ├ ┤ ┼`) at the crossing instead of the bare border line.
  Previously the route's vertical/horizontal segment was hidden by
  the protected border, making edges look "missing their initial
  portion" through subgraph boundaries.
- **Edge attach points anchor visually to the source box border**
  via a corner glyph (`└ ┘ ┐ ┌`). An edge whose source/target
  columns differ by one (boxes of different widths — common when
  layout pins boxes to their content) no longer looks detached at
  the source side.

## [1.22.0] - 2026-04-23

### Added — Phase 5 of the architecture cleanup: classDiagram support

Closes the largest "0% coverage" Mermaid diagram-type gap. UML class
diagrams (the third-most-used Mermaid type after flowchart and
sequence; staple of architecture/UML docs) now render in the viewer.

User-visible: paste a `classDiagram` block into any markdown file and
it renders alongside the existing flowchart / state / sequence / pie /
ER support. All 7 UML relationship types render with their proper
endpoints (`△` inheritance/realization, `◆` composition, `◇`
aggregation, arrows for association/dependency). ASCII fallback maps
each glyph to a distinct character (`^ # *`).

Internal — see `crates/mermaid-text/CHANGELOG.md` (mermaid-text 0.16.0)
for the full change list:
- New `class.rs` data model + `parser/class.rs` parser (37 unit tests).
- New `render/class.rs` renderer that synthesises a layered Graph for
  positioning and uses Phase 4's A\* router for edge routing.
- Extracted `render/box_table.rs` from `render/er.rs` — both renderers
  now share the box-with-attribute-table primitive (~150 LOC reduction
  in ER + zero duplication).
- 6 new snapshot fixtures + width-sweep + fuzz harness (50 mangled
  inputs, fixed-seed) guaranteeing parser never panics.

Tests: 545 mermaid-text tests pass (was 472); 284 binary tests pass
(unchanged). Clippy + fmt clean.

This phase ships the **5-phase architecture cleanup** in full:
1. text_layout foundation (1.20.4)
2. wrapped-cell tables (1.20.5)
3. own prose wrapping; visual_rows.rs deleted (1.21.0)
4. mermaid-text A\* edge routing (1.21.1)
5. classDiagram support (1.22.0)

## [1.21.1] - 2026-04-23

### Changed — Phase 4 of the architecture cleanup

- **mermaid-text 0.15.0**: edge routing consolidated into a single A\*
  pass per edge with try-straight → try-L fast path. Direction-aware
  crossing costs (`EdgeOccupiedHorizontal` / `EdgeOccupiedVertical`)
  let A\* avoid ugly overlaps while accepting clean perpendicular
  crossings. ~450 LOC of waypoint-hinting machinery deleted from the
  layered backend; per-edge dispatch consolidated into a new
  `layout::router` module. 19 new crossing-counter regression tests +
  5 dense-graph fixtures guard against tuning drift. See
  `crates/mermaid-text/CHANGELOG.md` for the full deletion list.

User-visible: flowcharts route more cleanly on average — fewer
zigzags through unrelated nodes, edge crossings prefer perpendicular
junctions over same-axis overlaps. All 63 existing visual snapshots
either match or have been reviewed and accepted as improvements.

## [1.21.0] - 2026-04-23

### Changed — Phase 3 of the architecture cleanup: own prose wrapping; visual_rows.rs deleted

The viewer no longer delegates wrapping to ratatui's `Paragraph::wrap`.
`DocBlock::Text` now carries a stable `TextBlockId`; the viewer caches a
`WrappedTextLayout { wrapped, physical_to_logical }` per block,
populated whenever `layout_width` changes — exactly the pattern Phase 2
established for tables. `block.height()` reads from the cache.

The visual-vs-logical rift introduced in 1.18.4 (and patched
reactively in 1.18.5) collapses back into one coordinate space:
`cursor_line`, `scroll_offset`, `total_lines`, link/anchor positions,
and search match positions all agree, by construction.

Internal:
- `src/ui/markdown_view/visual_rows.rs` — **deleted**.
- `update_text_visual_heights` → `update_text_layouts`. Populates the
  cache and updates `wrapped_height`.
- `source_line_at_width` → `source_line_at`; `logical_line_at_source_width`
  → `logical_line_at_source`. Both now consume the layout caches
  (`text_layouts` + `table_layouts`) instead of recomputing wrap on
  every call.
- `current_line_width` is 5 lines, reads cached `WrappedLine.width`.
- `apply_visual_or_cursor_highlight` lost the visual-→-logical
  conversion; cursor index = `cursor_line - block_start` directly.
- Text blocks render via plain `Paragraph::new(text).scroll((skip, 0))`;
  `Wrap { trim: false }` is gone.
- `WrappedLine::to_ratatui_line()` re-introduced as the single
  conversion site (previously hand-rolled in three places).
- `gutter.rs` extracted `build_gutter_lines` so the line-number logic
  is unit-testable without a `Frame` (5 new direct tests).
- `collect_match_lines` Text branch consults the cache; visual row =
  match index.
- Char-mode visual yank iterates the cached wrapped rows. Previously
  it iterated `text.lines` (logical) treating indices as visual rows
  — broken for any wrapped paragraph.

User-visible: nothing should change. Cursor, scroll, gutter, links,
search, yank all behave the same way they did in 1.20.5; the
implementation is just architecturally honest.

Tests: 284 binary tests pass (was 267 before Phase 3 work — +17 net,
including 12 new Phase 3 cases and 5 new gutter unit tests). 351
mermaid-text tests pass. Clippy + fmt clean.

Audit gate: Explore-agent pass found 1 real ship-blocker (char-mode
yank used logical line indices as visual rows — fixed before this
commit), 1 clarity nit on the gutter increment logic (refactored to a
single advance per emit), 1 stale doc comment (corrected). The plan's
"Phase 3.5" follow-up: merge `apply_block_highlight` and
`apply_visual_or_cursor_highlight` once the table path's clip-start
offset semantics are unified with text's full-block view.

## [1.20.5] - 2026-04-23

### Changed — Phase 2 of the architecture cleanup: wrapped-cell tables

Wide table cells now **wrap into extra physical rows** instead of
truncating with an ellipsis. Closes the largest user-visible markdown
gap surfaced by the research note (Suggestion 3). Both the inline
viewer and the expanded modal switch in this single ship.

User-visible:
- A 200-character cell on a narrow terminal renders across multiple
  rows with full content preserved, instead of `…`-truncated to fit.
- Vertical bars stay column-aligned across every physical sub-row of a
  given markdown row (top-aligned shorter cells; padded with blanks on
  continuation rows).
- The `[press ⏎ to expand]` hint disappears from inline tables that
  previously truncated — there's nothing to expand to anymore, the
  modal renders the same wrapped output.
- Header/body separator (`├─┼─┤`) fires only after the *last* sub-row
  of the header. No inter-body separators (matches GitHub / pandoc /
  termimad convention).

Internal:
- New private `WrappedRow` + `wrap_table_rows` + `emit_row_lines` in
  `src/ui/table_render.rs`. The expanded modal calls the same helpers
  — modal and inline are one pipeline.
- `state::TableLayout` gains `physical_to_source: Vec<u32>` so
  jump-to-source still lands on the right markdown row when the cursor
  sits on a wrapped sub-row. `source_line_at_width` takes the cache as
  a 4th argument; pre-draw fallback math preserves no-wrap behavior.
- `layout_table` returns `(Text, height, Vec<u32>)` instead of
  `(Text, height, bool)` — `was_truncated` is gone because nothing
  truncates any more.

Deletions (per the plan's "no dead surface area" gate):
- `src/ui/table_modal.rs::wrap_cell_spans` and its private helpers
  (`emit_wrapped_hard_line`, `merge_char_style_pairs`, `StyledChar`)
  + 7 unit tests — superseded by `text_layout::wrap_spans`.
- `src/markdown/mod.rs::cell_display_width` — superseded by
  `text_layout::measure`. Two callers in `markdown/renderer.rs`
  migrated.
- `src/ui/table_render.rs::truncate_spans` + 2 unit tests — wrapping
  replaces truncation.
- `was_truncated` flag in `layout_table` return tuple.

Tests:
- 5 new unit tests in `table_render.rs` covering wrap width-sweep,
  mixed-height row alignment, header-separator placement, no
  inter-body separators, `physical_to_source` mapping.
- 5 new snapshot tests via `insta` (added as a dev-dependency)
  covering 2-col / 5-col / styled / modal rendering.
- 11 deleted (the `wrap_spans_*` and `truncate_spans_*` tests of the
  retired helpers).
- 267 binary + 351 mermaid-text tests pass; clippy + fmt clean.

Net source-line delta: roughly **-180 lines**. Phase 2 is a deletion
phase with a feature on top.

## [1.20.4] - 2026-04-23

### Internal — Phase 1 of the architecture cleanup

Foundational refactor with no user-visible behaviour change. First step
of the 5-phase plan in `docs/markdown-text-architecture-plan.md`.

- New module `src/text_layout.rs` — single source of truth for
  display-width calculation over ratatui span lists.
  - `WrappedSpan { content: String, style, width: u16 }` — owned styled
    chunk with cached display width.
  - `WrappedLine { spans, width }` — one wrapped visual row.
  - `wrap_spans(spans, max_width) -> Vec<WrappedLine>` — greedy
    word-wrap; algorithm ported verbatim from
    `table_modal::wrap_cell_spans` so a Phase 2 swap is mechanical.
  - `measure(spans) -> u16` — total display width without allocation.
- `visual_rows::line_visual_rows` is now a 4-line adapter over
  `wrap_spans`. The old hand-written ceil-div on `UnicodeWidthStr`
  is gone; layout-width math has one implementation.
- `state::current_line_width` and `highlight::apply_block_highlight`
  use `text_layout::measure` instead of inline span-width sums.

Tests: +14 cases in `text_layout::tests`, including a width-sweep
harness over `[20, 40, 60, 80, 120, 200]`, idempotence (soft-wrap
inputs only — explicitly documented), hard-newline consumption,
combining-mark glue, wide CJK, mixed styles across wrap boundaries,
and `max_width == 0` short-circuit. 266 binary tests + 351 mermaid-text
tests still pass; clippy + fmt clean.

Quality gates audited (per `docs/markdown-text-architecture-plan.md`):
no dead code, no `#[allow(dead_code)]`, no unused dependencies, no
duplicated width-sum loops anywhere outside `text_layout::measure`,
rustdoc on every `pub` item.

Phases 2 + 3 (wrapped-cell tables, deletion of `visual_rows.rs` once
prose owns its wrapping) build directly on this module.

## [1.20.3] - 2026-04-23

### Changed

- **mermaid-text 0.14.5**: layered backend's barycenter sweep now
  augments the edge list with dummy nodes for long forward edges
  (one per intermediate rank). Dagre / graph-easy both do this so
  the within-layer ordering step sees a uniform graph; without it,
  long edges only nudge their endpoints during sorting and
  intermediate-layer real nodes stay where they happened to land.
  Visible win on flowcharts where a "skip" edge spans multiple
  layers occupied by other real nodes.

  First step of a planned layout-quality pass — next candidates
  (per a survey of dagre + graph-easy patterns): A* edge routing
  with crossing/turn penalties (graph-easy `Scout.pm`) and
  Brandes-Köpf x-coordinate assignment (dagre `position/bk.ts`).

## [1.20.2] - 2026-04-22

### Added

- **Request the Kitty keyboard enhancement protocol on startup.**
  Modern terminals (Ghostty, Kitty, WezTerm, recent iTerm2, foot)
  honour `PushKeyboardEnhancementFlags` and start sending precise
  modifier flags — Cmd surfaces as `KeyModifiers::SUPER`,
  distinguishable from `ALT` (Option / Esc-prefixed sequences).
  Without it, Cmd+arrow and Option+arrow both arrived as
  ALT-modified to the legacy keyboard layer, so the viewer couldn't
  bind them to different actions.

  Concrete win for Ghostty users with `macos-option-as-alt = true`:
  Cmd+Left/Right now triggers the line-start/end binding (via
  `SUPER+arrow`, added in 1.20.1) while Option+Left/Right keeps
  doing word jumps. macOS-native cursor behaviour out of the box.

  Older terminals (Terminal.app, Alacritty) silently ignore the
  request and keep working with the legacy fallbacks (Esc+f / Esc+b
  / Alt+arrow CSI codes — all still wired).

  Pop the flags on shutdown via `TerminalGuard::drop` so the
  terminal returns to its default mode after the app exits.

## [1.20.1] - 2026-04-22

### Fixed

- **Option+Right no longer pops the link picker.** macOS terminals
  (Terminal.app, iTerm2 default) send Option+Right as the literal
  bytes `Esc f` (the readline word-forward chord), which crossterm
  decodes as `KeyCode::Char('f')` with `KeyModifiers::ALT`. The bare
  `f` arm — which opens the `f` link picker — caught the Alt-modified
  variant too. Added explicit `Alt+f` / `Alt+b` arms ahead of the
  bare ones so word-jumps fire instead.

### Added

- **Cmd+Left/Right line jumps via Kitty keyboard protocol.**
  Crossterm reports Cmd as `KeyModifiers::SUPER` on terminals that
  speak the Kitty enhancement protocol (Kitty, recent WezTerm,
  iTerm2 with the protocol enabled). Bound `SUPER+Left/Right` to
  line start / end so users on those terminals get native macOS
  Cmd+arrow behaviour. On terminals that don't speak the protocol,
  Cmd+arrow either gets intercepted by the OS (no-op in the app)
  or arrives as Home/End / Esc+arrow — both already wired.

## [1.20.0] - 2026-04-22

### Added

- **Word-jump cursor keys.** The viewer's horizontal cursor now
  honours macOS-standard chords plus vim word motions:
  - **Option+Left / Option+Right** (Alt+Left/Right on Linux) — jump
    by whitespace-separated word.
  - **Home / End** (Cmd+Left / Cmd+Right via Terminal.app forwarding)
    — jump to line start / end.
  - **`w`** — next word; **`b`** — previous word; **`e`** — same as
    `w` for now (the viewer has no "yank to end of word" so the two
    semantics collapse).
  - **`^`** — line start; **`$`** — line end.

  Visual mode (`v`) extends the selection through word jumps too, so
  Option+Right after `v` selects a word at a time.

  Word definition is the simple "maximal run of non-whitespace"
  segmentation — same as terminal `readline` and most editors'
  default. Indexed by char position; multi-byte / wide chars (CJK,
  emoji) get the same approximation as the existing single-cell
  `h`/`l` arrows.

  Covered by 7 unit tests on `next_word_col` / `prev_word_col`.

## [1.19.2] - 2026-04-22

### Fixed

- **Mermaid modal text-zoom now responds to every press.** 1.19.1
  used `max_width`-based compaction, but mermaid-text only has three
  discrete compaction levels and only triggers them when budget <
  natural width — so once the diagram fit the budget, further
  presses did nothing (the user reported `+` worked once then `-`
  reset and that was it).

  Switched to driving the renderer with explicit `(layer_gap,
  node_gap)` overrides instead of a width budget. Defaults are
  `(6, 2)`; each `+` step adds `+2`/`+1`, each `-` step subtracts
  `2`/`1`, clamped to `[0, 24]` and `[0, 10]`. Result: every press
  produces a deterministically different layout (until the clamp
  hits), so the diagram visibly grows or shrinks as you'd expect.

  Required a new `gaps_override: Option<(usize, usize)>` field on
  `mermaid_text::RenderOptions` (mermaid-text 0.14.4) and a new
  `crate::mermaid::try_text_render_with_gaps` helper.

  Sequence diagrams still ignore zoom (no compaction pipeline at
  all). Pie / erDiagram ignore the gap override too — they have
  their own layout pipelines and respond only to `max_width`.

### Changed

- **mermaid-text 0.14.4**: add `RenderOptions::gaps_override` to
  expose `(layer_gap, node_gap)` directly, bypassing the
  `max_width`-driven compaction pipeline. Existing callers see no
  behaviour change (default `None`).

## [1.19.1] - 2026-04-22

### Fixed

- **Mermaid modal text-zoom now actually changes the diagram.** 1.19.0
  shifted the budget by ±20 cols per press, but `mermaid-text` only
  triggers compaction when the budget is *below* the natural rendering
  AND it returns the first compact level that fits — so a 20-col delta
  rarely crossed a threshold and the user only saw the footer change,
  not the diagram itself.

  The new formula:
  - `+` → request **natural** size (`max_width = None`, no compaction).
  - `-` → multiplicative shrink, budget = `modal_width × 0.7^|zoom|`.
    Each press shaves ~30% off the budget so the renderer reliably
    walks down its three discrete compaction levels.
  - `=` → reset to `0` (budget = modal width).

  Caveat unchanged: sequence diagrams have no compaction pass at all
  (fixed layout), so zoom is a no-op there. Pie / erDiagram honour the
  budget directly. Flowchart / state run through the three-level
  compaction pipeline.

## [1.19.0] - 2026-04-22

### Added

- **Zoom keys for the text-mode mermaid modal.** When the chart is too
  big for the modal, press `+` to request a more spacious layout, `-`
  for a more compact one, and `=` to reset. Each press re-runs
  `mermaid-text` synchronously at an adjusted `max_width` budget
  (modal_width + zoom × 20 cols), so the new layout shows up
  immediately. Scroll position resets on each zoom step so you land at
  the top-left of the re-rendered diagram.

  Caveat: `mermaid-text` compacts in discrete steps (its
  `LayoutConfig` levels), so a single press may or may not visibly
  change the diagram depending on whether it crosses a threshold.
  Sequence/pie/erDiagram have a fixed minimum spacing and won't
  compact past it. The footer shows the current zoom level when
  non-zero.

  Image-mode entries ignore the zoom keys — the protocol already
  auto-fits bitmaps to the modal rect.

## [1.18.5] - 2026-04-22

### Fixed

- **Horizontal cursor arrows stopped working after scrolling into a
  wrapped paragraph.** Regression introduced by 1.18.4's switch to
  visual-row coordinates. `current_line_width()` still indexed
  `text.lines` by the visual-row offset; on a wrapped line that
  offset pointed past the end of `text.lines`, so width returned 0.
  Two downstream effects:
  1. `clamp_cursor_col()` (called after every `j`/`k`) then reset
     `cursor_col` to 0.
  2. The Right-arrow handler's upper bound became `max = 0`, so
     pressing `l` / Right was a no-op.

  Fix: convert the visual-row offset to a logical line index via
  `visual_row_to_logical_in_block` before looking up `text.lines`.
  Covered by a new `current_line_width_handles_wrapped_lines` test.

## [1.18.4] - 2026-04-22

### Fixed

- **Scroll math is now in visual rows, not logical lines.** 1.18.3 fixed
  the scroll-time line reveal for soft-broken paragraphs but the bug
  survived for single source lines that were themselves wider than the
  viewport — exactly what happens in documents with prose paragraphs
  written as one long physical line (common in note-taking tools).
  User reproduction: a 180-char line at source line 105 in
  `personal_notes.md` wrapped visually but `block.height()` still
  returned 1, so scrolling past it shifted the following table by the
  missing rows.

  The fix moves the entire coordinate system to visual rows:

  - `DocBlock::height()` now returns wrapped visual-row counts for
    `Text` blocks (via a new `visual_height: Cell<u32>`), recomputed on
    every layout-width change by `update_text_visual_heights`.
  - `scroll_offset`, `cursor_line`, `total_lines`, and the visual
    selection range are all in visual rows. `j` / `k` move by one
    visual row, matching pager conventions (`less`, `bat`) rather than
    strict vim logical-line semantics.
  - Text blocks render via `Paragraph::new(full_text).scroll((N, 0))`
    instead of slicing by logical line, so ratatui's wrap and our
    scroll math agree on what's visible.
  - `recompute_positions` translates logical-in-block link and anchor
    indices to absolute visual rows so the `f` link picker and TOC
    jumps still land on the right row under wrapping.
  - `collect_match_lines` records matches in visual rows so `n` / `N`
    doc-search navigation jumps don't drift when wrapped paragraphs
    sit between matches.
  - `source_line_at` and `logical_line_at_source` gain width-aware
    variants (`_width`) used everywhere that converts between cursor
    position and source-line number (edit mode entry, `yy` / visual
    yank, link-picker line filtering).

  Gutter line numbers now track logical source lines (with blank
  continuation rows) rather than absolute visual rows, so long
  paragraphs show a single number on the first wrap row and blanks
  below — the correspondence users expect from an editor/pager.

## [1.18.3] - 2026-04-21

### Fixed

- **Lines near tables no longer "shift" or "appear" while scrolling.**
  Reported on a long-prose-followed-by-table layout: scrolling past the
  paragraph would reveal a line of text or a blank that wasn't visible
  a moment earlier, and the table itself would shift up/down by one or
  two rows.

  Root cause: pulldown-cmark joined every soft break inside a paragraph
  into a single `ratatui::Line` (with a space between the joined parts).
  When that single Line was wider than the viewport, `Paragraph::wrap`
  expanded it to N visual rows, but the scroll math counted it as 1
  logical line. The mismatch left N-1 visual rows worth of content
  hiding behind the wrap overflow, only to "reveal" themselves once
  scrolling shifted the line out of the rendered rect.

  Fix: preserve source line breaks during rendering so each source
  line becomes its own `ratatui::Line` and the logical/visual line
  counts match for the common prose case. Soft breaks inside links,
  table cells, and list items still emit a space because those
  contexts can't represent a per-line split correctly (LinkInfo
  records a single line/col range; table cells render via the table
  layout; list items track their bullet/indent only at `Tag::Item`).

  Also: stopped restamping `current_source_line` on `Event::End`,
  which previously rewound source-line tracking to the start of a
  multi-line paragraph and put the trailing rendered line on the
  wrong source line. The two changes ship together because the soft
  break flush surfaced the latent stamping bug.

## [1.18.2] - 2026-04-22

### Added

- **Nix flake**. `flake.nix` at the repo root makes
  `nix run github:leboiko/markdown-reader` work out of the box,
  same for `nix profile install` and embedding as a flake input
  in another configuration. Closes the Nix distribution gap from
  the md-tui competitive analysis.

  Build is via `pkgs.rustPlatform.buildRustPackage` with the
  workspace `Cargo.lock` for reproducibility — Nix prefetches
  every crate before the sandboxed build, no network in
  `cargo build`. `cargoBuildFlags = [ "--package"
  "markdown-tui-explorer" ]` skips the workspace-sibling
  `mermaid-text` bin so the output cleanly carries
  `bin/markdown-reader`.

  The dev shell (`nix develop`) brings in `rustc`, `cargo`,
  `rustfmt`, `clippy`, `cargo-deny`, `cargo-audit` — same tools
  CI uses, so contributors don't have to set them up locally.

- **`.github/workflows/nix.yml`** — runs `nix flake check` plus
  `nix build .#markdown-reader` on `ubuntu-latest` AND
  `macos-latest` for every push/PR that touches a flake-relevant
  file (flake itself, Cargo files, source). macOS coverage matters
  because half our user base is on Darwin and Nix-on-Darwin
  surfaces different sandbox bugs than Nix-on-Linux. Cached via
  `magic-nix-cache-action` so repeat builds are fast. Smoke-tests
  the resulting binary with `--help`.

- README updated with the Nix install path next to Homebrew + AUR
  + cargo. New `docs/RELEASING-NIX.md` explains the rolling-update
  model (Nix users get whatever's on master, version-pin via their
  own `flake.lock`) so we don't have to do anything per-release.

## [1.18.1] - 2026-04-22

### Added

- **AUR (Arch Linux User Repository) packaging**. Once the `-bin`
  package is registered (one-time manual step — see
  `docs/RELEASING-AUR.md`), Arch users can install with
  `yay -S markdown-reader-bin` (or any AUR helper). Closes the
  Arch distribution gap relative to `mdt` (which ships in pacman).
  - Templates: `packaging/aur/PKGBUILD-bin.tmpl` and
    `packaging/aur/SRCINFO-bin.tmpl` — both rendered together by
    `scripts/render-aur-pkgbuild.sh`. We hand-template `.SRCINFO`
    rather than relying on `makepkg --printsrcinfo` so non-Arch
    maintainers can publish without a container or local Arch
    install.
  - New release-workflow job `publish-aur` runs on every `v*` tag.
    Same `HAS_KEY`-guarded no-op-when-missing pattern as
    `publish-homebrew`, so an unconfigured fork stays green. When
    `AUR_SSH_KEY` is set, the job clones `markdown-reader-bin.git`
    from `aur.archlinux.org`, renders both files, and pushes a
    `markdown-reader X.Y.Z` commit.
  - Architectures: `x86_64-unknown-linux-gnu` and
    `aarch64-unknown-linux-gnu` (the same release tarballs the
    Homebrew formula consumes).
  - README updated with the AUR install path next to the existing
    Homebrew + cargo paths.

### Internal

- New `docs/RELEASING-AUR.md` with the one-time AUR account / SSH
  key / first-publish setup, plus the steps for setting up the CI
  secret to enable auto-publish on every release.

## [1.18.0] - 2026-04-22

### Added

- **Stdin piping**. `cat README.md | markdown-reader` (or any pipe
  source) now opens the streamed markdown directly in the viewer.
  Closes a real workflow gap and matches `mdt`'s `cat README.md |
  mdt` ergonomics. Implementation: when stdin is detected as a pipe
  (`std::io::stdin().is_terminal() == false`), the input is drained
  to a `tempfile::NamedTempFile` with a `.md` suffix, and that path
  is used as the initial focused tab. The CLI path argument is
  ignored in this mode. The temp file is cleaned up on exit.

  On Unix, file descriptor 0 is then re-pointed at `/dev/tty` via
  `dup2(2)` so crossterm can still read keyboard input — without
  this, every key read would return EOF and the TUI would deadlock.
  Windows uses Win32 console APIs directly so no redirect is
  needed there.

### Internal

- Added `IsTerminal` import + `drain_stdin_to_temp` /
  `redirect_stdin_to_tty` helpers in `src/main.rs`.
- 1 new test (`drain_stdin_writes_md_temp_file_with_content`)
  exercises the file-creation half (mocking global stdin in a unit
  test is awkward; the FFI half is best-tested via integration
  scripts which we don't have a harness for yet).

## [1.17.3] - 2026-04-22

### Changed

- **Link picker (`f`) now sorts by TARGET heading position, not by
  where the link text was written.** The user-reported "wrong order"
  was a sort-key mismatch: the picker was strictly source-ordered,
  which meant an intro paragraph's "see also: [last section]" link
  landed at picker position [1] even though its target was at the
  END of the document. Pressing `j/k` then jumped wildly across
  sections instead of walking the doc top-to-bottom.

  After the fix, the picker reads like a navigation index — the
  order matches the order users would encounter the destinations
  if they scrolled through the document. Concrete impact on the
  user's `personal_notes.md`: the picker's first 10 entries now
  match the visible TOC structure (System overview →
  One-sentence description → Big picture diagram → ...) instead of
  starting with three intro-paragraph links pointing at
  end-of-document sections.

  Tie-breaker: when two links resolve to the same heading, source
  position breaks the tie deterministically.

### Added

- `open_link_picker_intro_links_to_end_sort_to_bottom` — direct
  regression test for the user-reported scenario.
- Updated `open_link_picker_lists_links_by_target_position` (was
  `..._in_source_order`) to assert the new target-order behaviour.

## [1.17.2] - 2026-04-22

### Fixed

- **Link picker (`f`) now lists every link in source order, including
  ones pointing at headings with inline code or special characters.**
  The user-reported "wrong order" was actually two underlying bugs in
  the heading-anchor slugifier that caused TOC links to silently drop
  out of the picker:

  1. **Inline code in headings produced empty anchors.** The
     `Event::Code(text)` handler in the markdown renderer pushed a
     styled span but didn't append `text` to `heading_text` while
     inside a heading. So `### \`kg.nodes\`` slugged to `""` instead
     of `kgnodes`, and the TOC link `[\`kg.nodes\`](#kgnodes)` failed
     `has_target`. Fixed: `Event::Code` now appends to `heading_text`
     when `in_heading` is true.

  2. **Underscores were stripped from slugs.** `char::is_alphanumeric()`
     returns false for `_`, so `### \`foo_bar\`` slugged to `foobar`
     instead of `foo_bar`. TOC links of the form
     `[\`foo_bar\`](#foo_bar)` (a common pattern) failed `has_target`.
     Fixed: `_` is now in the keep-set alongside `-` and ` `.

  3. **Consecutive hyphens were collapsed.** GitHub's slugifier
     preserves them — `# A / B` slugs to `a--b` (each space becomes
     its own hyphen, slash drops). Our slugifier collapsed them to
     `a-b`, breaking links to multi-segment headings like
     `### \`x\` / \`y\` / \`z\``. Fixed: removed the collapse loop.

  Concrete impact on the user's `personal_notes.md` (1605 lines, 70
  internal links, heavy use of `### \`kg.foo\`` headings): the picker
  was silently dropping every `kg.*` and `search.*` TOC entry.
  After the fix, all 7 inline-code anchors at TOC positions [11]-[17]
  appear in correct source order between "Table shapes" and "Who
  writes."

### Added

- 5 new tests for the slugifier:
  `heading_with_inline_code_produces_correct_anchor`,
  `heading_mixing_text_and_inline_code_includes_both_in_anchor`,
  `heading_with_underscores_preserves_underscores_in_anchor`,
  `heading_with_multi_code_and_slash_produces_correct_anchor`,
  `anchor_consecutive_spaces_preserve_hyphens` (replaces the old
  collapse test).

### Internal

- Defensive sort + dedup-after-target-check from 1.17.1 still in
  place — they cover unrelated potential failure modes.

## [1.17.1] - 2026-04-22

### Fixed

- **Oversized text-mode mermaid diagrams no longer render as
  word-wrapped garbage in place.** When the diagram's natural width
  exceeds the viewer rect, `Paragraph` was wrapping each long line
  onto multiple terminal rows, fragmenting box-drawing chars
  (`┌──┐│└─┘`) into a 2D scatter of pieces. Now the in-place
  renderer detects overflow (max line width > rect inner width) and
  substitutes a clean placeholder that reports the natural vs
  available widths and points the user at `Enter` for the
  full-screen modal:

  ```
  ┌──────────────────────────────────────────────────────┐
  │                                                      │
  │     Mermaid diagram too wide to display in place    │
  │                                                      │
  │  Natural width: 142 cells, available: 78            │
  │                                                      │
  │            Press Enter to open in fullscreen        │
  │                                                      │
  └──────────────────────────────────────────────────────┘
  ```

  The full-screen modal continues to handle the same diagram fine
  via h_scroll/v_scroll. Only the in-place display changed —
  diagrams that fit are unaffected.

- **Link picker (`f`) is more defensive about source order.** Two
  small changes guarantee top-to-bottom ordering even if a future
  refactor breaks the underlying invariant:
  1. Sort the link list by `(line, col_start)` before iteration —
     a no-op when the input is already in source order, a guard
     otherwise.
  2. Move the `has_target` (anchor exists) check **before** the
     dedup check. Previously a missing-target link could claim its
     anchor in the dedup set and silently shadow a later
     same-anchor link that DID have a target.

### Added

- 5 new tests:
  - `open_link_picker_lists_links_in_source_order`
  - `open_link_picker_handles_lists_and_mixed_structures`
  - `open_link_picker_dedup_after_target_check`
  - `max_line_display_width_handles_empty_and_unicode`
  - `max_line_display_width_counts_unicode_box_drawing_correctly`

## [1.17.0] - 2026-04-22

### Added

- **Full-screen Mermaid modal** — press `Enter` on a mermaid block to
  open it in a 90% × 90% overlay with full-screen real estate. Solves
  the "diagram too big to read" problem that plagued large flowcharts,
  state machines, and dependency graphs.
  - **Image mode**: ratatui-image's `Resize::Fit(None)` now has the
    full terminal to work with (vs. the in-document slot's
    `max_height` cap of ~30 cells). Most diagrams jump from "blob you
    can't read" to "actually legible" without any new code path.
  - **Text mode**: same `h_scroll` / `v_scroll` viewport pattern as
    the existing table modal, so wide ASCII diagrams pan instead of
    getting clipped to the right edge.
  - **Source / Failed / Pending fallbacks**: each renders into the
    same modal frame with mode-appropriate footer text (e.g. "render
    failed: {msg}"), so the user sees something meaningful regardless
    of cache state.
  - **Live cache reads**: the renderer never caches the entry into
    `MermaidModalState` — a background image render that finishes
    while the modal is open lights up on the next frame.

  Keybindings mirror the table modal exactly so muscle memory carries
  over: `j/k/h/l` (1 step), `d/u`/`PageUp`/`PageDown` (½-page),
  `g+g` (top), `G` (bottom), `0/$` (h-pan to edges), `H/L` (½-width
  h-step), `q/Esc/Enter` to close. Mouse: scroll wheel pans, click
  outside closes.

  Block resolution mirrors the table modal: prefer the mermaid block
  the cursor is inside; otherwise fall back to the first one
  intersecting the viewport. The `Enter` viewer handler tries table
  first then mermaid (mutually exclusive — only one modal opens).

### Internal

- New `Focus::MermaidModal` variant + `MermaidModalState` (5-field
  struct: `tab_id`, `block_id`, `source`, `h_scroll`, `v_scroll`).
- New `src/app/mermaid_modal.rs` (open + key + mouse handlers
  mirroring `table_modal.rs`).
- New `src/ui/mermaid_modal.rs` (renderer with image/text/source/
  pending dispatch + `slice_str_at` helper for grapheme-aware
  horizontal slicing).
- Tab switches close the mermaid modal (consistent with the table
  modal's tab-switch close behaviour).
- File reload closes the mermaid modal when the reloaded tab is the
  one the modal was opened on (stale `block_id`).
- 9 new tests cover open-under-cursor, fall-back-to-viewport,
  no-block no-op, close-on-q/Esc/Enter, scroll arithmetic with
  saturation, and `gg` / `0` resets. Plus 3 unit tests for the
  unicode-aware `slice_str_at` helper.

## [1.16.5] - 2026-04-22

### Internal

- **CI green again on stable 1.95.** Three classes of breakage,
  all build-tooling rather than user-visible:
  - **Clippy** (6 errors): `collapsible_match` × 4 in
    `key_handlers.rs` and `renderer.rs` (lifted nested `if`s into
    match guards), `explicit_counter_loop` × 2 (`(N..).zip(iter)`
    pattern), `manual_checked_division` × 1 in `table_render.rs`
    (`checked_div` instead of guarded division).
  - **Rustfmt**: drift from incremental edits picked up by the new
    `cargo fmt --all -- --check` gate. Re-formatted, no semantic
    changes.
  - **cargo-deny**: two transitive `unmaintained` advisories from
    `syntect`'s deps (`bincode 1.3.3` /
    [`RUSTSEC-2025-0141`](https://rustsec.org/advisories/RUSTSEC-2025-0141)
    and `yaml-rust 0.4.5` /
    [`RUSTSEC-2024-0320`](https://rustsec.org/advisories/RUSTSEC-2024-0320))
    started failing the build. Both lack a safe upgrade
    upstream — added narrow ignores in `deny.toml` with reason
    comments + a quarterly re-audit reminder. The advisories
    surface in `cargo audit` regardless; that job is
    `continue-on-error: true`.

## [1.16.4] - 2026-04-22

### Fixed

- **Nested-list rendering: each child bullet now gets its own line.**
  Previously, the FIRST nested item under each parent was concatenated
  to the parent's line (e.g. `• System overview ◦ One-sentence
  description` on one line, with subsequent siblings indented
  correctly on their own lines). Visible on any markdown TOC with
  nested bullets — including the user-reported `personal_notes.md`
  case. The bug was in `Tag::Item`: it didn't flush the parent's
  still-open content line before pushing the nested bullet.
  Subsequent nested items rendered correctly because the prior
  sibling's `TagEnd::Item` flushed for them. New regression test
  asserts each of 7 items in a 2-level nested list lands on its
  own line and contains no other items' text.

## [1.16.3] - 2026-04-22

### Fixed

- **Edge labels for parallel and multi-outgoing edges stack
  cleanly off the arrow row** (via `mermaid-text` 0.14.2).
  Visible on the README CI/CD pipeline (`pass` above the arrow,
  `skip` below) and the canonical TD state machine
  (`done`/`error` share a single row instead of stacking).
  Free upgrade.

## [1.16.2] - 2026-04-22

### Fixed

- **`mermaid-text` README's "Demo" Input/Output section no longer
  double-renders the same diagram.** 1.16.0's auto-detect was
  catching the Input block (`graph LR; A → B → C → D`) and
  rendering it as Mermaid even though it was meant to display the
  literal source. Tagged the Input as ` ```text ` so it stays raw,
  paired with the existing Output block that shows the rendered
  result.

## [1.16.1] - 2026-04-22

### Removed

- **Dropped the per-block "Rendered output" dogfood code blocks
  from `crates/mermaid-text/README.md`.** They were added in 1.16.0
  to make the README readable in viewers without Mermaid support,
  but in viewers that do render Mermaid (the TUI's auto-detect, our
  own image pipeline, GitHub web) every diagram appeared twice —
  once rendered, once as text below. The dogfood goal is better
  served by the existing CLI quickstart (`mermaid-text < diagram.mmd`)
  and the architecture-diagram comparison block (which stays — it
  showcases the sugiyama backend's alternative output, not a
  duplicate of the mermaid source).

## [1.16.0] - 2026-04-22

### Added

- **Untagged ` ``` ` fences whose first line declares a Mermaid
  diagram now auto-render as Mermaid blocks** (instead of falling
  through to plain code-block display). The detection is tight to
  avoid false positives:
  - `graph` / `flowchart` must be followed by an explicit direction
    token (`TD`, `TB`, `BT`, `LR`, `RL`).
  - Other declarations (`sequenceDiagram`, `stateDiagram-v2`,
    `erDiagram`, `pie`, `gantt`, `journey`, `mindmap`, `timeline`,
    `quadrantChart`, `classDiagram`, `gitGraph`, `requirement`,
    `C4*`) must be the entire first line, with documented
    exceptions for `pie title`, `pie showData`, `gantt dateFormat`.
  - Plain code with a leading `graph = {}` or natural prose like
    `"sequenceDiagram is great"` stays a code block.

  Catches the common authoring mistake of writing ` ``` ` instead
  of ` ```mermaid `, which silently broke rendering of two diagrams
  in `mermaid-text`'s own README until 1.16.0. Both readme blocks
  now also have explicit `mermaid` tags as belt-and-suspenders.

### Changed

- **`mermaid-text` README ships with rendered text-output blocks
  below every Mermaid example.** The README now eats its own dog
  food — every diagram source is followed by the text-mode output
  `mermaid-text` produces, so the README reads correctly in any
  viewer (GitHub, terminal, plain-text grep) regardless of whether
  the viewer renders Mermaid.

## [1.15.1] - 2026-04-22

### Fixed

- **Sugiyama-backend chrome glitches reduced** (via `mermaid-text`
  0.14.1). The architecture-diagram opt-in now has wider inter-
  layer gaps and cleaner junctions. Free upgrade.

## [1.15.0] - 2026-04-22

### Added

- **Sugiyama layout backend (opt-in)** for flat dependency graphs
  (via `mermaid-text` 0.14.0). The mermaid-text CLI gains a
  `--sugiyama` flag and `RenderOptions::backend` for embedded
  callers. Better crossing minimisation + Brandes-Köpf coordinate
  assignment + long-edge dummy nodes via the [`ascii-dag`] crate.
  Default behaviour unchanged — `Native` remains the default
  backend until subgraph and parallel-edge support land in the
  Sugiyama wrapper.

### Changed

- MSRV bumped to 1.92 to match `ascii-dag`'s minimum.

[`ascii-dag`]: https://crates.io/crates/ascii-dag

## [1.14.0] - 2026-04-22

### Fixed

- **Subgraph labels in mixed-direction diagrams have breathing room
  from the border** (via `mermaid-text` 0.13.0). Phase 3 of the
  parallel-edge work: `direction TB` subgraphs inside an `LR` graph
  (and vice versa) widen their bounds when they contain
  parallel-edge labels, with the layered layout pre-allocating the
  same extra space so external nodes don't collide. Visible on the
  README Supervisor (`creates`/`panics`) example. Free upgrade.

## [1.13.5] - 2026-04-22

### Fixed

- **TD/BT state diagrams with cycles render their back-edge entry
  cleanly** (via `mermaid-text` 0.12.2). The garbled `├┤` glyph
  pair at the back-edge source is now a proper L-corner (`├┘`
  for TD, `├┐` for BT). Visible on the canonical README state
  machine. Free upgrade.

## [1.13.4] - 2026-04-22

### Fixed

- **erDiagram relationships now visually connect their entity boxes**
  (via `mermaid-text` 0.12.1). The cardinality glyphs and label
  used to float in a detached row below both boxes — readers had
  to mentally connect them to the entities above. Now the line
  sits at the entity-name row of both boxes, merging into the
  side borders via `┤` and `├` tee glyphs. The README CUSTOMER↔ORDER
  example reads as a single diagram instead of two stacked artefacts.
  Free upgrade.

## [1.13.3] - 2026-04-22

### Fixed

- **Cramped parallel-edge labels in flowcharts and state diagrams
  finally have breathing room** (via `mermaid-text` 0.12.0). When
  two or more labelled edges connect the same node pair (CI/CD's
  `pass`/`skip`, Supervisor's `creates`/`panics`, state diagrams
  with `done`/`task` bidirectional pairs), the inter-layer gap
  now widens to give each label its own row (LR/RL) or column
  (TD/BT). Closes ROADMAP items #2 + #4. Free upgrade.

## [1.13.2] - 2026-04-22

### Fixed

- **State diagrams with back-edges read much more clearly** (via
  `mermaid-text` 0.11.2). The back-edge in cyclic diagrams (most
  TD state machines) now routes around the perimeter instead of
  threading through the diagram body — forward edges and their
  labels stay in clean channels. Free upgrade.

## [1.13.1] - 2026-04-22

### Changed

- **`erDiagram` visual polish** (via `mermaid-text` 0.11.1). Phase
  2 of the erDiagram series: entity boxes now render with attribute
  tables inside (type / name / keys columns), and relationship
  arrows carry single-character cardinality glyphs at each endpoint
  (`1`, `?`, `+`, `*`). Free upgrade.

## [1.13.0] - 2026-04-22

### Added

- **`erDiagram` support** in markdown mermaid blocks (via
  `mermaid-text` 0.11.0). The most-requested missing diagram
  type per ROADMAP now renders natively. Phase 1 — entity-name
  boxes in source-order row, relationships drawn as labelled
  arrows with `1:N` style cardinality summaries, dashed lines for
  non-identifying (`..`) relationships.
- Phase 2 (attribute tables + crow's-foot cardinality glyphs)
  and Phase 3 (grid layout) ship in subsequent `mermaid-text`
  0.11.x releases. Free upgrade — no markdown-reader code
  changes.

## [1.12.1] - 2026-04-22

### Changed

- **Crossing-minimisation hardening** in flowchart and state
  diagrams (via `mermaid-text` 0.10.1). Adds median + transpose
  passes alongside the existing barycenter sweep — no visible
  change on the current gallery (barycenter alone was already
  optimal on these diagrams) but produces tighter layouts on
  pathologically dense graphs that older code would settle into
  sub-optimal local minima. Free upgrade.

## [1.12.0] - 2026-04-22

### Changed

- **Long-edge routing in flowchart and state diagrams** (via
  `mermaid-text` 0.10.0). Edges spanning more than one layer now
  get per-intermediate-layer waypoints, giving them a near-
  straight channel through the layout instead of detouring
  around intervening nodes. Phase A.1 of the layered-layout
  improvements series; Phases A.2 (Brandes-Köpf compaction) and
  A.3 (median + transpose crossing min) ship in subsequent
  `mermaid-text` 0.10.x releases.
- **Source-breaking for external consumers of `mermaid-text`**:
  `layered::layout` now returns `LayoutResult` instead of a
  position `HashMap`; `render::render` gains a fourth parameter
  for waypoints. No surface-level changes in markdown-reader
  itself — bumped to 1.12.0 to reflect the dep's minor bump.

## [1.11.7] - 2026-04-22

### Changed

- **Sequence-diagram polish** in markdown mermaid blocks (via
  `mermaid-text` 0.9.7): bottom participant boxes mirror the top
  (matches Mermaid's bracketed-lifeline convention), and block
  tags split into two `[…]` brackets (`╔═[alt]══[cache hit]═══╗`
  instead of `╔═[alt: cache hit]═══╗`) to match Mermaid's
  badge-plus-condition style. Free upgrade — no markdown-reader
  code changes.

## [1.11.6] - 2026-04-22

### Changed

- **Mermaid TD/BT diagrams: arrow tips merge into destination box
  borders** (via `mermaid-text` 0.9.6). Previously `▾` sat one row
  above each `┌────┐` top border, creating a visible gap in TUI
  display. Now renders as `┌─▾─┐` — the arrow visually connects
  to the box. LR/RL flows already had no gap (cell adjacency).
  Free upgrade — no markdown-reader code changes.

## [1.11.5] - 2026-04-22

### Fixed

- **Edge labels no longer puncture node or subgraph borders** in
  flowchart and state diagrams (via `mermaid-text` 0.9.5). The
  Supervisor pattern's `panics` label inside Factory's bottom
  border, the keyboard-lock state diagram's `EvNumLockPressed`
  overwriting node corners, and similar issues across five state-
  diagram snapshots are all fixed. Free upgrade — no
  markdown-reader code changes.

## [1.11.4] - 2026-04-21

### Added

- **`pie` chart support** in markdown mermaid blocks (via
  `mermaid-text` 0.9.4). First new diagram type since
  `sequenceDiagram`. Renders as a horizontal bar chart with
  optional title and optional `showData` value column. Free
  upgrade — no markdown-reader code changes.

## [1.11.3] - 2026-04-21

### Added

- **Sequence-diagram block statements** in markdown mermaid blocks
  (via `mermaid-text` 0.9.3). `loop`/`alt`/`opt`/`par`/`critical`/
  `break` and their continuation keywords (`else`/`and`/`option`)
  render as labelled rectangles spanning the columns of inner
  messages, with proper nesting and inset for nested blocks.
  Completes the four-part sequence-diagram polish series. Free
  upgrade — no markdown-reader code changes.

## [1.11.2] - 2026-04-21

### Added

- **Sequence-diagram activation bars** in markdown mermaid blocks
  (via `mermaid-text` 0.9.2). Both `activate X` / `deactivate X`
  directives and the inline `A->>+B` / `B-->>-A` shorthand render
  as heavy `┃` overlays on participant lifelines. Free upgrade —
  no markdown-reader code changes.

## [1.11.1] - 2026-04-19

### Added

- **Sequence-diagram notes** in markdown mermaid blocks (via
  `mermaid-text` 0.9.1). `note left of X : text`,
  `note right of X : text`, `note over X : text`, and the
  multi-anchor `note over X,Y : text` form all render now —
  rounded boxes anchored to participant columns. `<br>` /
  `<br/>` in note text becomes a real line break. Free upgrade —
  no markdown-reader code changes.

## [1.11.0] - 2026-04-20

### Added

- **`autonumber` directive in mermaid sequence diagrams** (via
  `mermaid-text` 0.9.0). API call sequences in markdown files now
  show `[1]`, `[2]`, `[3]` … prefixes when the source has
  `autonumber`. Mid-diagram re-base (`autonumber 100`) and pause
  (`autonumber off`) both honoured. Free upgrade — no
  markdown-reader code changes.
- Foundation data model for the rest of sequence-diagram polish
  (notes, activation bars, block brackets); those features land
  in subsequent `mermaid-text` 0.9.x releases.

## [1.10.1] - 2026-04-20

### Added

- **Notes anchored to states** in mermaid state diagrams (via
  `mermaid-text` 0.8.1). `note left of X : text`,
  `note right of X : text`, `note over X : text`, plus the
  multi-line `note left of X / … / end note` form. Each note
  renders as a small rounded box connected to its anchor by a
  dotted, no-arrow line. Free upgrade — no markdown-reader code
  changes.

## [1.10.0] - 2026-04-20

### Added

- **`classDef`, `class`, and `:::className` shorthand** for both
  mermaid flowcharts and state diagrams (via `mermaid-text` 0.8.0).
  Define a colour palette once with `classDef cache fill:#234,…`
  then apply it across many states with `class A,B,C cache` or
  inline (`A:::cache --> B:::warn`). Subgraphs / composite states
  coloured via `class CompositeId styleName` get a coloured
  border. Free upgrade — no markdown-reader code changes; the
  call into `mermaid_text::render_with_width` already passes
  `--color` through.
- **`style` and `linkStyle` now apply to state diagrams** (they
  worked for flowcharts since 0.4.0; were silently skipped for
  state diagrams until now).

## [1.9.2] - 2026-04-20

### Added

- **State diagrams now render `<<choice>>`, `<<fork>>`, and
  `<<join>>` shape modifiers** (via `mermaid-text` 0.7.2). Choice
  points show as decision diamonds; fork / join synchronisation
  bars render as thick lines perpendicular to the flow direction
  (vertical `┃` in LR layouts, horizontal `━━━` in TB). State
  diagrams with branch points (auth flows, Sagas,
  retry-with-conditional) and parallel-flow synchronisation (CI
  orchestration, distributed fan-out / fan-in) now read correctly
  instead of as a chain of identical rounded boxes.

## [1.9.1] - 2026-04-20

### Fixed

- **Edge labels in mermaid diagrams no longer overwrite node interior
  text.** Picks up `mermaid-text` 0.7.1 which expanded the label
  placement candidate set and added a node-interior collision check.
  The user's circuit-breaker FSM rendering used to show a stray `5`
  inside the OPEN state (from the edge label `5 consecutive failures`
  spilling onto the box content); now the label lands on a clean row
  below the segment and OPEN's content is intact.

## [1.9.0] - 2026-04-20

### Changed

- **Mermaid state diagrams now default to `LR` direction.** In a text
  canvas, TB (Mermaid's spec default) inserts `layer_gap` blank rows
  between each row of nodes, so a typical 4-state chain balloons into
  40+ rows — most of it empty. LR keeps the chain horizontal. The
  user's circuit-breaker FSM drops from ~52 rows to ~11 rows. Users
  who want the old layout can add `direction TB` to the diagram
  source. Bumps `mermaid-text` to 0.7.0.

## [1.8.2] - 2026-04-20

### Fixed

- **Scrolling inside a tall mermaid diagram now works.** v1.8.1 stopped
  the layout from clamping the reserved height, but the text-mode
  renderer (`AsciiDiagram`, `SourceOnly`, `Failed`) still always drew
  the diagram from line 0 of the text — `Paragraph::new(text)` ignores
  scroll offsets — so the user saw the top of the diagram pinned in
  place no matter how far they scrolled into it. Now the renderer
  slices the diagram lines by the scroll offset before passing them to
  `Paragraph`, mirroring the `DocBlock::Text` path. Tall composite
  state diagrams scroll smoothly through their full height.

## [1.8.1] - 2026-04-20

### Fixed

- **Tall mermaid diagrams are no longer cut off.** Text-mode diagrams
  (the `AsciiDiagram` cache variant — anything rendered through
  figurehead / `mermaid-text`) used to be clamped to
  `mermaid_max_height` (default 30 lines) when sizing their layout slot.
  A composite-state diagram or any flowchart taller than 30 lines had
  its bottom rows silently unreachable: scrolling moved past the
  reserved region into the next document block instead of revealing
  more of the diagram. Layout now reserves the diagram's actual line
  count, with a 1000-line defensive safety cap. `mermaid_max_height`
  still applies to image renders and source-text fallbacks where the
  bound is meaningful.

## [1.8.0] - 2026-04-20

### Added

- **Mermaid state diagrams now render inline.** `stateDiagram` and
  `stateDiagram-v2` blocks in markdown files are rendered as Unicode
  box-drawing art (previously fell back to showing the raw source).
  Includes `[*]` start/end markers, transitions with labels,
  `STATE : description` accumulation, `state "Display" as Id`, and
  per-diagram direction overrides.
- **Composite states `state X { … }`** with recursive nesting and
  per-composite `[*]` scope render as nested rounded rectangles.
  External edges to / from composite IDs are automatically rewritten
  to land on the composite's inner start / end marker so the arrow
  connects visibly to the composite border region.
- Bumped `mermaid-text` dependency to **0.6.0**.

### Fixed

- **Back-edge perimeter paths now visibly connect to their boxes.**
  Any flowchart (or state diagram) with a back-edge (`C --> A` when
  `A` is upstream of `C`) previously rendered the perimeter line and
  arrow tip with a 1-cell gap to each node's border. `mermaid-text`
  0.6.0 stamps `┬`/`┴` (or `├`/`┤` for TD/BT) junction glyphs at both
  ends so the connection reads cleanly. Surfaces constantly in retry
  loops in state diagrams.

## [1.7.1] - 2026-04-17

### Added
- **`mermaid-text` library crate** (`crates/mermaid-text/`). A standalone
  MIT Rust library that renders Mermaid flowcharts as Unicode box-drawing
  text — no browser, no image protocols, pure Rust. Supports
  `graph`/`flowchart` with LR/TD/RL/BT directions, node shapes
  (rectangle, rounded, diamond, circle), edge labels, and Sugiyama-style
  layered layout. Published as a workspace member; will be released as
  an independent crate.
- **Text-mode mermaid rendering** via `mermaid-text`. Flowcharts in
  Text mode or on non-graphics terminals render as Unicode art instead
  of raw source. Sequence/state/class diagrams still fall back to source
  (Phase 2-3 of `mermaid-text`).
- **Visible block cursor** at `(cursor_line, cursor_col)`. A single-cell
  highlight in `accent` colour shows the exact horizontal position in
  both normal and visual modes, making `h`/`l` movement and `v`
  character selection visually trackable.

### Fixed
- **Mermaid cache invalidated on resize.** Cached `AsciiDiagram` text
  is fixed-width; resizing the viewer now clears the mermaid cache so
  diagrams re-render at the new width.
- **Flowchart parser skips mermaid keywords.** `subgraph`, `direction`,
  `end`, `style`, `classDef`, `click`, `linkStyle` are no longer
  treated as node definitions. `<br/>` tags are stripped from labels.

## [1.7.0] - 2026-04-17

### Added
- **Mermaid rendering settings.** Press `c` → Mermaid section to choose
  Auto / Text / Image rendering mode. `mermaid_max_height` in
  config.toml caps diagram height (default 30 lines, was hardcoded 50).
- **`has_limited_rendering` diagrams (state diagrams) now try
  text-mode rendering** instead of falling through to raw source.
  Infrastructure for `AsciiDiagram` cache variant is in place; the
  text renderer is currently stubbed (the only candidate — figurehead
  0.4.3 — has fatal bugs for TUI use: debug prints, panics, freezes).

### Fixed
- **Link picker (`f`) now updates the cursor.** Selecting a heading
  via `f` jumped the scroll but left `cursor_line` at its old position.
  The next `j`/`k` would snap back to the pre-jump location. Now uses
  `cursor_line + scroll_to_cursor_centered` like all other jumps.
- **Stale mermaid image results no longer overwrite text-mode entries.**
  After switching rendering mode, in-flight image tasks that complete
  are discarded if the cache entry is no longer `Pending`.

## [1.6.4] - 2026-04-17

### Fixed
- **Mermaid renders no longer peg the CPU.** Added a 30-second timeout
  per render and a cap of 2 concurrent render tasks.
  `mermaid-rs-renderer` is pre-1.0 and can hang on certain diagram
  types; previously a hung render would run forever at 100% CPU.  With
  multiple diagrams queued (e.g. after a theme change clears the
  cache), every core could be saturated.  Now: hung renders time out
  cleanly (the diagram shows an error footer), and at most 2 render
  threads run simultaneously.

### Changed
- **Compact tree indentation.** Reduced per-level indent from 2 spaces
  to 1 space and switched expand/collapse markers from `▼`/`▶` to
  the narrower `▾`/`▸`.  At depth 5, filenames now start 5 characters
  earlier — enough to show the full name on most terminals instead of
  truncating.

## [1.6.2] - 2026-04-17

### Fixed
- **Duplicate key events on Windows.** crossterm emits both
  `KeyEventKind::Press` and `KeyEventKind::Release` for every keystroke
  on Windows; the event loop was forwarding both, causing every action
  to fire twice. Now only `Press` events are forwarded. No effect on
  macOS/Linux (they only emit `Press`). Fixes #1.

## [1.6.1] - 2026-04-17

### Changed
- **Code quality: zero clippy pedantic warnings.** Eliminated all 181
  pedantic lint warnings across the codebase: 62 integer-cast warnings
  resolved via new saturating-cast helpers in `src/cast.rs`
  (`u32_sat`, `u16_sat`, `u16_from_u32`); 19 infallible casts replaced
  with `From` trait calls; remaining 100 warnings fixed mechanically
  (redundant closures, `let...else`, inlined format vars, merged match
  arms, items-before-statements, etc.).
- **Module split: `app.rs` (4093 lines) → `src/app/` (7 files,
  largest 1009 lines).** Key handlers, search, file operations, yank,
  table-modal logic, and tests each live in focused submodules.
  `App` struct and top-level dispatch stay in `mod.rs`.
- **Module split: `markdown_view.rs` (2000 lines) → `src/ui/markdown_view/`
  (8 files, largest 528 lines).** Draw, state, highlight, mermaid draw,
  gutter, visual-row math, and tests each in their own file.
- **All production `unwrap()` calls replaced** with `let Some(...) else { return }` guards.

## [1.6.0] - 2026-04-17

### Added
- **Character-wise visual mode (`v`).** Press `v` in the viewer to
  start a character-level selection. `h`/`l`/`Left`/`Right` move the
  cursor horizontally within the line; `j`/`k`/`d`/`u`/`gg`/`G` move
  vertically and clamp the column to the new line's width. `y` yanks
  the exact character range to the clipboard; `Esc`/`v` cancels.
  First/last lines of the selection are partially highlighted; middle
  lines are fully highlighted. Spans are split at column boundaries
  preserving per-span styles.
- **Horizontal cursor (`cursor_col`).** The viewer now tracks a
  column position within the current logical line. `h`/`l` move it
  left/right. The status bar shows `col N` so the position is always
  visible.
- **Line-wise visual mode is now `V`** (uppercase, was also `V`
  before) and shows `VISUAL LINE` in the status bar. `v` (lowercase)
  is character-wise and shows `VISUAL`. Matches vim convention.

### Changed
- `VisualRange` now carries `mode` (`Char`/`Line`), `anchor_col`,
  and `cursor_col` fields alongside the existing line fields.
  `char_range_on_line` is the single method callers use to determine
  highlighting — no mode-branching in the rendering pipeline.

## [1.5.3] - 2026-04-17

### Fixed
- **Search-jump now lands on the correct line.** `logical_line_at_source`
  was returning the *last* logical line whose source number matched the
  target, but the same source line can appear at multiple rendered
  positions (heading + trailing blank, list End-event dip back to the
  list's start line). The last occurrence is a rendering artifact; the
  first is the actual content. Now exact matches return the first
  occurrence immediately. Approximate matches (target inside a joined
  paragraph) still scan the full vector for the closest preceding line.

## [1.5.2] - 2026-04-17

### Fixed
- **Cursor no longer jumps back to line 1 on Linux.** On Linux,
  `inotify` fires `IN_ACCESS` events when a file is read (not just
  modified). Our 500ms-debounced file watcher treated those as changes,
  triggering a reload that reset the cursor and scroll to 0. Now
  `reload_changed_tabs` compares the new content against the existing
  `tab.view.content` and skips the reload when nothing actually changed.
  Genuine reloads also preserve the cursor position (clamped to the new
  document length) instead of always resetting to line 1.
- **`markdown-reader path/file.md` now opens the file immediately.**
  Previously, passing a file path (instead of a directory) produced an
  empty tree because the app used the file itself as the tree root.
  Now the root is set to the file's parent directory, the tree is
  populated normally, and the file is opened in a tab on startup.
- **Borderless viewer when the file tree is hidden.** Pressing
  `Shift+H` to hide the tree now also removes the viewer's outer
  border, giving the markdown content full terminal width and height.
  `[` and `]` (tree width adjustment) are no-ops while the tree is
  hidden. Pressing `Shift+H` again restores both the tree and the
  border.

### Changed
- `App::new` now takes an optional `initial_file: Option<PathBuf>`
  parameter for the file-path-as-argument feature.

## [1.5.1] - 2026-04-17

### Fixed
- **File-tree discovery is dramatically faster on large repos.** The
  recursive per-directory walker (`max_depth(1)` + re-recurse) was
  re-reading and re-compiling `.gitignore` matchers at every directory
  level, which scaled pathologically on monorepos with deep trees.
  Replaced with a single `ignore::WalkBuilder::build_parallel()` pass
  that amortises the ignore-matcher cost across worker threads, then
  folds the flat path list into a sorted `FileEntry` tree.

## [1.5.0] - 2026-04-17

### Added
- **LaTeX math rendering.** Inline math (`$...$`) and display math
  (`$$...$$`) are now parsed via pulldown-cmark's `ENABLE_MATH` option
  and rendered as Unicode-approximated text. Greek letters (`α`, `β`,
  `π`, …), operators (`∑`, `∫`, `∇`, `∞`, …), fractions (`a/b`),
  square roots (`√(x)`), and super/subscripts (`x²`, `xᵢ`) display
  as readable Unicode. Display math renders in a bordered block
  labelled `math`, mirroring the code-block style. Zero new
  dependencies — pure Rust string conversion in `src/markdown/math.rs`.

## [1.4.3] - 2026-04-16

### Fixed
- **Table modal preserved only the first span's colour when slicing for
  horizontal scroll.** The first span on every row is the left border
  `│` styled with `table_border`, so the whole row — including cell
  text and header text — inherited the border's muted colour, making
  the modal unreadable on every theme. `slice_line_at` now walks the
  line span-by-span, keeping each span's original style, and only
  replaces a span's content with the correct display-width slice.
  Double-width characters straddling the left edge are still
  replaced with a single space so column alignment stays consistent.

## [1.4.2] - 2026-04-16

### Changed
- **Trimmed transitive dependencies.** Dropped `image-defaults` from
  `ratatui-image` and `default-features` from `image` — we only use the
  `RgbaImage`/`DynamicImage` types to shuttle pixels from `tiny_skia`
  (mermaid rasterization) to `ratatui-image`, never to decode image
  files. Removing the format decoders also removes the
  `ravif → rav1e → bitstream-io → core2` chain that was triggering a
  "yanked dependency" warning on every build. Significantly smaller
  compile time and binary. No functional change.

## [1.4.1] - 2026-04-16

### Fixed
- **`Enter` now expands the table under the cursor** rather than the first
  table that happens to intersect the viewport.  Falls back to the
  first-visible table when the cursor is on prose, preserving the old
  "click anywhere to expand" behaviour.
- **Table modal contrast** — the expanded-table modal's grid borders
  were rendered with a colour tuned for the main viewer background but
  drawn against the modal's tinted background, which made the grid
  barely visible on light themes (GitHub Light in particular).  The
  modal body now uses the viewer background directly; the focused-border
  colour around the outer frame still signals "this is a modal".

### Changed
- README now includes screenshots (viewer overview, global search,
  GitHub Light with settings) and lists all eight themes in the
  Features section (Solarized Light and Gruvbox Light were missing from
  the count).  The settings-modal keybinding description mentions the
  new "search preview" option.

## [1.4.0] - 2026-04-16

### Added
- **Global search modal.** Press `/` in the Tree or Viewer to open a
  full-screen search pane. Results are grouped per file with a match
  count and a preview of the first match (full-line or ~80-char
  snippet, selectable in Settings). `j`/`k`/arrows/`Ctrl+n`/`Ctrl+p`
  navigate; `Enter` opens the selected file in a new tab; `Tab`
  toggles between Files and Content modes; `Esc` dismisses. Click a
  row to open it, click outside to dismiss.
- **Smartcase search.** Lowercase query = case-insensitive match;
  any uppercase character in the query = case-sensitive. An `Aa`
  / `aA` indicator in the modal footer shows the active mode. No
  manual toggle required.
- **Jump to match line on open.** Confirming a content-search result
  opens the file and places the viewer cursor on the first-match
  source line, centred in the viewport.
- **Tree auto-expand on open.** Whenever a file is opened
  programmatically (search, link follow, session restore), the file
  tree expands any collapsed ancestor directories so the file's row
  is visible and selected.
- **Vim-style visual-line mode in the viewer.** Press `V` to start a
  line-wise selection; `j`/`k`/`d`/`u`/`gg`/`G`/`PageDown`/`PageUp`
  extend the range; `y` yanks the selection to the clipboard via
  OSC 52 and exits; `Esc` or `V` cancels. Status bar shows
  `VISUAL` while active. `yy` in normal mode copies the current
  cursor line.
- **Search preview setting.** New `Search preview` section in the
  Settings modal toggles between Full line (default) and Snippet
  (~80 chars) previews in the search modal. Persisted in
  `config.toml` as `search_preview`.
- **Cursor position in the status bar.** The status bar now shows
  `(cursor_line / total_lines, percentage)` so `d`/`u`/`gg`/`G`
  navigation is reflected immediately. (Already shipped in 1.3.0;
  this release adds the `VISUAL` label override.)

### Fixed
- **GitHub Light theme: invisible tab and status-bar labels.** The
  `accent` and `selection_fg` colors in the GitHub Light palette
  were both the same blue, so text drawn on an accent background
  (active tab name, focus indicator) rendered blue-on-blue and
  vanished. A new `Palette::on_accent_fg` field disambiguates the
  two roles; for GitHub Light it's set to white.
- **Search-jump to the right source line inside lists and
  paragraphs.** Previously the inverse source-to-logical mapping
  assumed `source_lines` was monotonically non-decreasing, but
  pulldown-cmark's End-of-list events can cause dips (e.g.
  `[..., 165, 160, 167, ...]`), leading to wrong jumps for any
  match whose target line lived after a list. The scan now walks
  the full vector and returns the last candidate whose source
  `<= target`.
- **Gutter line numbers now align with wrapped content.** The
  gutter paragraph previously rendered one number per logical
  line against a wrapping content paragraph, so the two drifted
  vertically on long lines. The gutter now emits blank
  continuation rows that match the content's wrap count, so a
  line number always sits next to its content.
- **Table header source-line tracking.** pulldown-cmark does not
  emit `Tag::TableRow` for a table's header — cells live directly
  inside `Tag::TableHead` — so the header's source line was
  recorded as 0 regardless of the table's actual position. Now
  captured from `Tag::TableHead`'s own span.
- **`pending_jump` no longer leaks on read failure.** A new
  `Action::FileLoadFailed` variant fires when the async read
  fails, clearing the pending jump so a later unrelated file
  load cannot inherit a stale target.
- **Misleading search-truncation footer.** The "N more" count was
  derived by subtracting a file cap from a match count. Replaced
  with a clear `"results capped at N files"` message.

### Changed
- **`:N` go-to-line now centres the target** to match the UX of
  search-result jumps. Both are long-distance jumps; neither
  should park the cursor at the viewport edge.
- **Content search counts all matches per file.** Previously the
  search broke after the first match in each file; the new
  modal needs the count for its per-file display.
- **`edtui` upgraded to 0.11.2** (already in 1.2.0) now with
  `default-features = false` to drop the `arboard` clipboard
  dependency we do not use. Smaller binary, headless-safe.

## [1.3.0] - 2026-04-15

### Fixed
- **Doc-search navigation now moves the viewer cursor.** `n`/`N` and the
  auto-jump to the first match were mutating `scroll_offset` directly,
  leaving `cursor_line` stranded at its old position. Press `j`/`k`
  after `n` now moves the cursor from the match row, as expected.
- **Cursor highlight no longer disappears over tables and mermaid
  blocks.** The highlight code now runs for `DocBlock::Text`,
  `DocBlock::Table`, and the source-text fallback of `DocBlock::Mermaid`
  via a shared `patch_cursor_highlight()` helper. Mermaid blocks in
  image mode render a 1-row background bar beneath the image so the
  cursor is still visible around the image padding.
- **Entering edit mode inside a table or mermaid block lands on the
  correct source line.** `source_line_at` previously returned only the
  block's opening line, so `i` from the middle of a 20-row table dropped
  you on the header. Tables now track per-row source lines via a new
  `TableBlock::row_source_lines` vector populated from
  pulldown-cmark's `OffsetIter`. Mermaid blocks interpolate as
  `fence + 1 + K`, clamped to the content length — same pattern code
  blocks already use for their content rows.

### Added
- **Cursor position in the viewer status bar.** The status bar now
  shows `(cursor_line / total_lines, percentage)` instead of the old
  scroll-based percentage, so `d`/`u`/`gg`/`G`/`PageDown`/`PageUp`
  navigation is reflected immediately even when the cursor stays
  on-screen.

## [1.2.0] - 2026-04-15

### Added
- **Visible viewer cursor.** The viewer now shows a highlighted cursor row
  (background from `palette.selection_bg`, carries through line wrapping)
  that moves with `j`/`k`/`d`/`u`/`PageDown`/`PageUp`/`gg`/`G`. Scroll
  follows the cursor when it would leave the viewport, so the observable
  behaviour of "press `j` to scroll down" is preserved while unlocking a
  proper notion of "where I am" for future features.
- **Vim-style edit mode** via
  [edtui](https://crates.io/crates/edtui) 0.11.2. Press `i` in the viewer
  to drop into a modal editor at the exact source line of the viewer
  cursor. Normal/Insert/Visual modes with vim motions (`w`, `b`, `e`,
  `gg`, `G`, `0`, `$`, `dd`, `yy`, `p`, etc.). `:w` saves atomically
  (tempfile + rename), `:q` returns to the rendered view, `:wq` does
  both, `:q!` force-discards unsaved changes. Undo/redo via `u` /
  `Ctrl+r`. The editor theme tracks the active UI palette.
- **Source-line plumbing through the renderer.** pulldown-cmark byte
  offsets are now threaded through `MdRenderer` so every rendered logical
  line reports its originating source line. `DocBlock::Text` carries a
  parallel `source_lines: Vec<u32>`; `DocBlock::Mermaid` and `TableBlock`
  carry `source_line: u32`. This is what powers exact cursor-to-editor
  positioning and unlocks future line-aware features.
- **Git status refresh on save.** Editing a file and pressing `:w` now
  recolors its entry in the file tree immediately — new files turn
  yellow (modified) as soon as the write lands, no git poll wait.

### Changed
- `j`/`k`/`d`/`u`/`PageDown`/`PageUp`/`gg`/`G` in the viewer now move a
  cursor rather than the scroll offset directly. Scroll follows cursor,
  so the visible effect is the same — but the cursor is the new primary
  concept for "where I am".
- `edtui` is pulled in with `default-features = false` to avoid the
  `arboard` clipboard dependency. Our app handles mouse and clipboard
  separately, and this keeps the binary smaller and headless-safe.

### Fixed
- Mouse events are now ignored while `Focus::Editor` is active, so clicks
  in the tree panel during editing no longer select and open files.

## [1.1.0] - 2026-04-14

### Added
- **Syntax highlighting for fenced code blocks.** Fenced blocks with a
  language tag (`rust`, `python`, `javascript`, `go`, `json`, `bash`, and
  many more) are now tokenised and colored inline. Implemented via
  [syntect](https://crates.io/crates/syntect) with the pure-Rust
  `default-fancy` feature — no C dependencies, no onig. Each UI theme
  maps to a bundled syntect theme so colors track the active palette.
- **Table modal mouse support.** The full-screen table viewer (`Enter`
  on a table) now responds to the mouse wheel: plain scroll pans rows,
  `Shift`+scroll pans columns, and clicking outside the modal closes it.
- **Column-boundary horizontal panning in the table modal.** `h` and `l`
  now snap to the previous/next column boundary rather than moving a
  single cell at a time. `H` and `L` pan half a page instead of a fixed
  ten cells, making wide tables dramatically faster to navigate.
- **`scroll_left` / `scroll_right` (`MouseEventKind::ScrollLeft` /
  `ScrollRight`)** are handled where terminals emit them, mapping to
  one-column-boundary pans.

### Fixed
- **Code block right-border alignment.** Lines containing multi-byte
  characters (em dashes, CJK, emoji) no longer push the box frame out of
  alignment. Width measurement now uses `unicode-width` display cells
  throughout instead of byte length.

### Changed
- `render_markdown` and `MarkdownViewState::load` now take the active
  `Theme` so fenced code blocks can be highlighted with a matching
  syntect theme. Callers inside the crate are updated accordingly.

[1.1.0]: https://github.com/leboiko/markdown-reader/releases/tag/v1.1.0
