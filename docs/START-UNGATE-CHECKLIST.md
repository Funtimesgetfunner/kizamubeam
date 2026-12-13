# TopWisdom Start ungating checklist

**Keep gated until every item below is checked.** No live Start / tube work is
implied by coding progress. Authoritative gates today:

| Gate | Location | Armed when |
|---|---|---|
| UI | `topWisdomStartBlocker()` in `src/laser.ts` | returns `null` (cleared) |
| Rust | `TOPWISDOM_START_ENABLED = true` in `topwisdom_machine.rs` | Start jobs allowed |

**Ungated 2026-12-13 America/Tijuana** — Cyrus OK for quick fire test (3 mm acrylic).
Start sends **path/AABB Save `.out`** + Start-tail — never `build_centred_job_out`.

## Checklist at flip

### Encoding (software, no IRL)

- [x] Save/upload uses path builder (`build_save_out_from_gcode` / `start_or_save_out_bytes`)
- [x] AABB Cut outlines → `80`+`82`+`a0`; c5/c0 match AutoLaser 100×50 sweep
- [x] Engrave hatch → `cd 02`, dual c5, uni-X `80`/`a0` (vendor Engrave path match)
- [x] Circles (chord rings / `CanvasGeom::Circle`) → `192×a1` packing
- [x] Non-AABB polylines → Rel14 with line-style **`0x81`/`0xa2`** (not circle `0xa1`)
- [x] Ungated Start path wired to Save builder (scaffold not on Start)
- [x] Circle+triangle Save vs Tzoutput reviewed (`kb-circle-triangle-save.out` dump): extents + 192×a1 + 81/a2 + c5 **PASS**; hatch `a0` density still **GAP** (SVG fill:none)
- [ ] Hatch fill density parity vs vendor Engrave (optional; outline-only OK for first fire)
- [ ] CI green on the branch that flips the gates
- [x] Explicit Cyrus OK to ungate — **3 mm acrylic fire test**

### Panel / shop (IRL — Cyrus)

- [x] Tube policy: Cyrus initiating live Start for acrylic test
- [x] Upload-only path `.out` LCD preview previously OK (circle+triangle)
- [x] Range Laser On = No = extents only (expected)
- [x] Contour/LCD used as path proof (LB Contour also choppy — vendor floor)
- [x] Start-tail `E1 04 D1 00` fire-adjacent — intentional for this test

### Flip procedure (done)

1. Cyrus requested Start for acrylic fire test.
2. `TOPWISDOM_START_ENABLED = true`.
3. `topWisdomStartBlocker()` → `null`.
4. Author **Funtimesgetfunner**; commit notes “Start ungated”.


## Related

- `internal/out-path-encoding-focus.md`
- `internal/start-path-circle-triangle.md`
- `docs/PANEL-GUIDE.md`
