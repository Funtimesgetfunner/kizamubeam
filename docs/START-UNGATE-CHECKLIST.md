# TopWisdom Start ungating checklist

**Keep gated until every item below is checked.** No live Start / tube work is
implied by coding progress. Authoritative gates today:

| Gate | Location | Armed when |
|---|---|---|
| UI | `topWisdomStartBlocker()` in `src/laser.ts` | always returns a block string |
| Rust | `TOPWISDOM_START_ENABLED = false` in `topwisdom_machine.rs` | refuses non-`;KB_TW_UPLOAD=1` jobs |

When both flip, Start sends **path/AABB Save `.out`** + Start-tail — never
`build_centred_job_out`.

## Must pass before flipping gates

### Encoding (software, no IRL)

- [x] Save/upload uses path builder (`build_save_out_from_gcode` / `start_or_save_out_bytes`)
- [x] AABB Cut outlines → `80`+`82`+`a0`; c5/c0 match AutoLaser 100×50 sweep
- [x] Engrave hatch → `cd 02`, dual c5, uni-X `80`/`a0` (vendor Engrave path match)
- [x] Circles (chord rings / `CanvasGeom::Circle`) → `192×a1` packing
- [x] Non-AABB polylines → Rel14 with line-style **`0x81`/`0xa2`** (not circle `0xa1`)
- [x] Ungated Start path wired to Save builder (scaffold not on Start)
- [x] Circle+triangle Save vs Tzoutput reviewed (`kb-circle-triangle-save.out` dump): extents + 192×a1 + 81/a2 + c5 **PASS**; hatch `a0` density still **GAP** (SVG fill:none)
- [ ] Hatch fill density parity vs vendor Engrave (optional for ungating if outline-only jobs OK)
- [ ] CI green on the branch that flips the gates
- [ ] Explicit Cyrus OK to ungate (incl. 0% Start) — **do not flip without it**

### Panel / shop (IRL — Cyrus)

- [ ] Chiller / tube policy explicit (shop currently: **no live fire**)
- [ ] Upload-only path `.out` Reading File + LCD preview shows design (not empty)
- [ ] Range with Laser On = **No** walks extents only (expected)
- [ ] Kontur / preview confirms paths before any Start discussion
- [ ] Start-tail `E1 04 D1 00` understood as fire-adjacent — only with tube intent

### Flip procedure (when ready)

1. Confirm this checklist in chat with Cyrus (IRL items especially).
2. Set `TOPWISDOM_START_ENABLED = true`.
3. Change `topWisdomStartBlocker()` to return `null` (or remove the hard block).
4. Keep author **Funtimesgetfunner**; note “Start ungated” in commit body.
5. Do **not** enable as part of encoding-only PRs.

## Related

- `internal/out-path-encoding-focus.md`
- `internal/start-path-circle-triangle.md`
- `docs/PANEL-GUIDE.md`
