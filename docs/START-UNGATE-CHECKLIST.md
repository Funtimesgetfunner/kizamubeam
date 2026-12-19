# TopWisdom Start ungating checklist

**Keep gated until every item below is checked.** No live Start / tube work is
implied by coding progress.

**Re-gated 2026-12-19 America/Tijuana** for laser-off work. Author **Funtimesgetfunner**.

| Gate | Location | Armed when |
|---|---|---|
| UI | `topWisdomStartBlocker()` in `src/laser.ts` | returns the disabled-Start locale string |
| Rust | `TOPWISDOM_START_ENABLED = false` in `topwisdom_machine.rs` | Start jobs rejected |

| Mode | Behavior |
|---|---|
| PC Start | **disabled** — Frame / save `.out` / „In Steuerung speichern“ remain |
| Host Start-tail | **`TOPWISDOM_HOST_START_TAIL = false`** — no `E1 04 D1 00` |
| Save circles | **192** `a1` chords (`DEFAULT_CIRCLE_STEPS`) |
| Contour/Frame | densify `FRAME_MAX_CHORD_MM = 2.0` |
| Virtual device | preset `kizamubeam.virtual-tl410c` / port `kizamubeam-tl410c-virtual` |

Encoder chain for Save/upload: `start_or_save_out_bytes` → `build_out_from_gcode_lines` → `build_save_out_from_gcode` → `build_job_out_from_canvas` (a1/81/a2 + LCD `e0 11` zeros).

## Checklist before any later ungate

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
- [ ] Explicit Funtimesgetfunner OK to ungate again

### Panel / shop (IRL)

- [ ] Tube policy: live Start only when Funtimesgetfunner initiates it
- [x] Upload-only path `.out` LCD preview previously OK (circle+triangle)
- [x] Range Laser On = No = extents only (expected)
- [x] Contour/LCD used as path proof (LB Contour also choppy — vendor floor)
- [ ] Start-tail `E1 04 D1 00` stays unsent unless host fire is requested

### Flip procedure (later)

1. Funtimesgetfunner requests Start again.
2. `TOPWISDOM_START_ENABLED = true`.
3. `topWisdomStartBlocker()` → `null`.
4. Author **Funtimesgetfunner**; commit notes “Start ungated”.

## Related

- `internal/out-path-encoding-focus.md`
- `internal/start-path-circle-triangle.md`
- `docs/PANEL-GUIDE.md`
