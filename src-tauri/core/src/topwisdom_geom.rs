//! Canvas geometry → TopWisdom path layers (polyline, circle, hatch).
//!
//! Millimetres, y up, origin at the design bbox min (same placement as the
//! Tzoutput circle sitting at `(r, r)` in job space). **Not** the Start path:
//! [`crate::topwisdom_body::build_centred_job_out`] stays extents-only.
//! Cut power/feed default to zero — do not invent fire.

use crate::topwisdom_body::{
    build_layered_job_out, hatch_path_ops, mm_to_units, polyline_path_ops, tzoutput_layer_a_header,
    tzoutput_layer_b_header, LayerHeaderSpec, PathLayer, PathOp, ScaffoldCutParams,
};

/// Vendor circle used ~192 compact steps (r ≈ 36.3 mm).
pub const DEFAULT_CIRCLE_STEPS: u32 = 192;

/// One canvas primitive in millimetres (y up).
#[derive(Debug, Clone)]
pub enum CanvasGeom {
    /// Open or closed polyline. `flag20` → compact `0xa1`/`0xa2`/`0xa3`.
    Polyline {
        pts_mm: Vec<(f64, f64)>,
        flag20: bool,
    },
    /// Sampled circle, start at `(cx+r, cy)`, CCW, `steps` compact moves.
    Circle {
        cx_mm: f64,
        cy_mm: f64,
        r_mm: f64,
        steps: u32,
        flag20: bool,
    },
    /// Fill scanlines as Tzoutput `0x80` + `0xa0` pairs (not SVG raster).
    Hatch {
        segs_mm: Vec<((f64, f64), (f64, f64))>,
    },
}

/// One layer of canvas geometry plus its `c5`/`c0`/`e0 11` table.
#[derive(Debug, Clone)]
pub struct CanvasLayer {
    pub header: LayerHeaderSpec,
    pub geom: Vec<CanvasGeom>,
}

/// Path-bearing header with **zero** power/feed. `e0 11` / `cd` follow the
/// Tzoutput two-layer sample (index 0 or 1). Index ≥ 2 reuses layer-B bytes —
/// **unconfirmed** (no 3-layer vendor file).
pub fn path_layer_header(index: usize) -> LayerHeaderSpec {
    let mut spec = if index == 0 {
        tzoutput_layer_a_header()
    } else {
        tzoutput_layer_b_header()
    };
    spec.cut = ScaffoldCutParams::default();
    spec
}

fn geom_points_mm(g: &CanvasGeom) -> Vec<(f64, f64)> {
    match g {
        CanvasGeom::Polyline { pts_mm, .. } => pts_mm.clone(),
        CanvasGeom::Circle {
            cx_mm, cy_mm, r_mm, ..
        } => vec![
            (*cx_mm - *r_mm, *cy_mm - *r_mm),
            (*cx_mm + *r_mm, *cy_mm + *r_mm),
        ],
        CanvasGeom::Hatch { segs_mm } => segs_mm
            .iter()
            .flat_map(|&(a, b)| [a, b])
            .collect(),
    }
}

/// Axis-aligned bounds of every primitive, millimetres.
pub fn canvas_bounds_mm(layers: &[CanvasLayer]) -> Option<(f64, f64, f64, f64)> {
    let mut any = false;
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for layer in layers {
        for g in &layer.geom {
            for (x, y) in geom_points_mm(g) {
                any = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if any {
        Some((min_x, min_y, max_x, max_y))
    } else {
        None
    }
}

fn pt_um(p: (f64, f64), origin_mm: (f64, f64)) -> (i64, i64) {
    (mm_to_units(p.0 - origin_mm.0), mm_to_units(p.1 - origin_mm.1))
}

/// Sample a circle in µm, start east of centre, CCW, last point = start.
pub fn sample_circle_um(cx: i64, cy: i64, r: i64, steps: u32) -> ((i64, i64), Vec<(i64, i64)>) {
    let n = steps.max(3);
    let start = (cx + r, cy);
    let mut pts = Vec::with_capacity(n as usize);
    for i in 1..=n {
        let t = (i as f64) / (n as f64) * std::f64::consts::TAU;
        let x = cx as f64 + r as f64 * t.cos();
        let y = cy as f64 + r as f64 * t.sin();
        pts.push((x.round() as i64, y.round() as i64));
    }
    (start, pts)
}

/// Translate canvas millimetres (minus `origin_mm`) into [`PathOp`]s.
pub fn canvas_geom_to_ops(geom: &[CanvasGeom], origin_mm: (f64, f64)) -> Vec<PathOp> {
    let mut out = Vec::new();
    for g in geom {
        match g {
            CanvasGeom::Polyline { pts_mm, flag20 } => {
                if pts_mm.is_empty() {
                    continue;
                }
                let start = pt_um(pts_mm[0], origin_mm);
                let rest: Vec<_> = pts_mm[1..].iter().map(|p| pt_um(*p, origin_mm)).collect();
                out.extend(polyline_path_ops(start, &rest, *flag20));
            }
            CanvasGeom::Circle {
                cx_mm,
                cy_mm,
                r_mm,
                steps,
                flag20,
            } => {
                let c = pt_um((*cx_mm, *cy_mm), origin_mm);
                let r = mm_to_units(*r_mm);
                let (start, pts) = sample_circle_um(c.0, c.1, r, *steps);
                out.extend(polyline_path_ops(start, &pts, *flag20));
            }
            CanvasGeom::Hatch { segs_mm } => {
                let segs: Vec<_> = segs_mm
                    .iter()
                    .map(|&(a, b)| {
                        let p0 = pt_um(a, origin_mm);
                        let p1 = pt_um(b, origin_mm);
                        (p0.0, p0.1, p1.0, p1.1)
                    })
                    .collect();
                out.extend(hatch_path_ops(&segs));
            }
        }
    }
    out
}

/// Emit an on-disk XOR `.out` from canvas layers. Extents from geometry bbox.
/// Empty geometry is an error. Start is **not** this function.
pub fn build_job_out_from_canvas(filename: &str, layers: &[CanvasLayer]) -> Result<Vec<u8>, String> {
    let (min_x, min_y, max_x, max_y) =
        canvas_bounds_mm(layers).ok_or_else(|| "no canvas geometry".to_string())?;
    let width = (max_x - min_x).abs().max(1.0);
    let height = (max_y - min_y).abs().max(1.0);
    let origin = (min_x, min_y);
    let ops: Vec<Vec<PathOp>> = layers
        .iter()
        .map(|l| canvas_geom_to_ops(&l.geom, origin))
        .collect();
    if ops.iter().all(|o| o.is_empty()) {
        return Err("no path ops from canvas geometry".into());
    }
    let path_layers: Vec<PathLayer<'_>> = layers
        .iter()
        .zip(ops.iter())
        .map(|(l, o)| PathLayer {
            header: l.header,
            ops: o.as_slice(),
        })
        .collect();
    build_layered_job_out(filename, width, height, &path_layers, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topwisdom;
    use crate::topwisdom_body::{
        decode_path_ops, first_path_offset, hatch_path_ops, inspect_out_file, op, polyline_path_ops,
        reconstruct_path_xy, BODY_SECTION_END, PathOp,
    };

    #[test]
    fn canvas_circle_polyline_hatch_emits_paths_not_bbox_only() {
        let layers = [
            CanvasLayer {
                header: path_layer_header(0),
                geom: vec![CanvasGeom::Circle {
                    cx_mm: 20.0,
                    cy_mm: 20.0,
                    r_mm: 10.0,
                    steps: 48,
                    flag20: true,
                }],
            },
            CanvasLayer {
                header: path_layer_header(1),
                geom: vec![
                    CanvasGeom::Polyline {
                        pts_mm: vec![(5.0, 32.0), (35.0, 32.0), (20.0, 50.0), (5.0, 32.0)],
                        flag20: true,
                    },
                    CanvasGeom::Hatch {
                        segs_mm: vec![((10.0, 36.0), (30.0, 36.0)), ((12.0, 38.0), (28.0, 38.0))],
                    },
                ],
            },
        ];
        let bytes = build_job_out_from_canvas("CANVAS", &layers).expect("emit");
        let (name, w, h) = inspect_out_file(&bytes).expect("inspect");
        assert_eq!(name, "CANVAS");
        assert!((w - 30.0).abs() < 0.02, "w={w}");
        assert!((h - 40.0).abs() < 0.02, "h={h}");

        let f = topwisdom::decode(&bytes).expect("decode");
        let e2 = f
            .body
            .windows(2)
            .filter(|w| *w == [op::MARKER, 0x02])
            .count();
        assert_eq!(e2, 2, "layer-B header + section-end");
        assert!(f.body.ends_with(&BODY_SECTION_END));

        let path0 = first_path_offset(&f.body).expect("path0");
        let layer_b_at = f.body[path0..]
            .windows(2)
            .position(|w| w == [op::MARKER, 0x02])
            .map(|i| path0 + i)
            .expect("layer B e2 02");
        let circle = decode_path_ops(&f.body[path0..layer_b_at]).expect("circle ops");
        let xy = reconstruct_path_xy(&circle);
        assert!(xy.len() >= 48);
        let ring: Vec<_> = xy.iter().skip(2).copied().collect();
        let mx: i64 = ring.iter().map(|p| p.0).sum::<i64>() / ring.len() as i64;
        let my: i64 = ring.iter().map(|p| p.1).sum::<i64>() / ring.len() as i64;
        assert!((mx - 15_000).abs() < 80, "mx={mx}");
        assert!((my - 10_000).abs() < 80, "my={my}");
        assert_eq!(xy[0], *xy.last().unwrap());

        let path1 = layer_b_at + 80;
        let end = f.body.len() - BODY_SECTION_END.len();
        let layer_b = decode_path_ops(&f.body[path1..end]).expect("layer B");
        assert!(layer_b.iter().any(|o| matches!(o, PathOp::PairA0 { .. })));
        let n_a0 = layer_b
            .iter()
            .filter(|o| matches!(o, PathOp::PairA0 { .. }))
            .count();
        assert_eq!(n_a0, 2);

        let mut i = 0;
        let mut saw_zero_power = false;
        while i + 4 <= f.body.len() {
            if f.body[i] == op::PARAM && f.body[i + 1] == 0x01 {
                assert_eq!(&f.body[i + 2..i + 4], &[0, 0], "no invented fire");
                saw_zero_power = true;
                break;
            }
            i += 1;
        }
        assert!(saw_zero_power);
    }

    #[test]
    fn hatch_ops_are_abs_then_a0() {
        let ops = hatch_path_ops(&[(1000, 2000, 5000, 2000)]);
        assert_eq!(
            ops,
            vec![
                PathOp::AbsXy { x: 1000, y: 2000 },
                PathOp::PairA0 { a: 5000, b: 2000 },
            ]
        );
    }

    #[test]
    fn polyline_restarts_abs_when_step_exceeds_14bit() {
        let ops = polyline_path_ops((0, 0), &[(20_000, 0)], true);
        assert!(ops.iter().any(|o| matches!(o, PathOp::AbsXy { x: 20_000, .. })));
    }

    #[test]
    fn one_layer_canvas_has_single_follow_on_trailer() {
        let layers = [CanvasLayer {
            header: path_layer_header(0),
            geom: vec![CanvasGeom::Polyline {
                pts_mm: vec![(0.0, 0.0), (10.0, 0.0), (10.0, 5.0)],
                flag20: true,
            }],
        }];
        let bytes = build_job_out_from_canvas("LINE", &layers).expect("emit");
        let f = topwisdom::decode(&bytes).expect("decode");
        let e2 = f
            .body
            .windows(2)
            .filter(|w| *w == [op::MARKER, 0x02])
            .count();
        assert_eq!(e2, 1, "one-layer job: only the section-end e2 02");
        assert!(f.body.ends_with(&BODY_SECTION_END));
    }
}
