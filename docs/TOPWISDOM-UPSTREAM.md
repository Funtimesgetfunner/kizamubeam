# TopWisdom / TL-410 — notes for an upstream KizamuBeam PR

See the canonical copy in the protocol repo (kept in sync):

https://github.com/Funtimesgetfunner/tl410-protocol/blob/main/docs/UPSTREAM-PR.md

## Fork pointers

- Repo: https://github.com/Funtimesgetfunner/kizamubeam-tl410  
- Branch: `topwisdom-tl410`  
- Unsigned Windows beta: https://github.com/Funtimesgetfunner/kizamubeam-tl410/releases/tag/v0.1.0-beta.1  

## Maintainer facts

- **GPL:** app remains GPL-3.0-or-later; protocol docs are also GPL-3.0-or-later.
- **Start:** disabled for `fw === 'topwisdom'` until `.out` encodes real design paths (rect/square AutoLaser files are extents-only).
- **No vendor decompile** in the public protocol tree.

## Draft PR summary (paste into GitHub)

```markdown
## Summary

Adds optional firmware `topwisdom` for TopWisdom / TZ DSP controllers (reference: TL-410C @ 19200 8N1, XOR 0x63). Laser-off Move/Frame/Home/Stop/upload proven on shop hardware. **Start stays disabled** because `.out` jobs still reskin an AutoLaser bounding-box scaffold (safe for Range/upload; unsafe as a cut of arbitrary art).

Protocol notes (GPL-3.0-or-later, no published vendor decompile): https://github.com/Funtimesgetfunner/tl410-protocol

## Type of change

- [x] New feature

## Tests

- [x] `cargo test -p kizamubeam-core` (reskin≡square69, 100mm c5 preserve, container round-trip)
- [ ] `npm run build`
- [ ] Desktop smoke: connect TopWisdom, Frame only (no Start)

## Machine safety

- [x] This change affects machine control.
- Shop TL-410C, tube off / no chiller: jog, abs Move, Frame, `.out` upload, Stop. Start intentionally blocked in UI + Rust.
```
