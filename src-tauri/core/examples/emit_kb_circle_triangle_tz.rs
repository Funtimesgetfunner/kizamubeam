//! Emit KB Save for circle+triangle at Tzoutput placement (not a Tzoutput body clone).
//!
//! Usage:
//!   cargo run -p kizamubeam-core --example emit_kb_circle_triangle_tz -- <out-path>
//!
//! Start stays gated; this is file Save only.

fn main() {
    use kizamubeam_core::topwisdom_geom::{
        build_job_out_from_canvas, cut_params_from_layer_smin_smax,
        engrave_params_from_layer_smin_smax, path_layer_header_at, CanvasGeom, CanvasLayer,
        DEFAULT_CIRCLE_STEPS,
    };

    // Same placement as vendor Tzoutput / canvas_circle_triangle_placement_matches_tzoutput_extents.
    let r = 36.306;
    let layers = [
        CanvasLayer {
            header: path_layer_header_at(
                1,
                0,
                false,
                cut_params_from_layer_smin_smax(20.0, 30.0, 6000.0),
            ),
            geom: vec![CanvasGeom::Circle {
                cx_mm: r,
                cy_mm: r,
                r_mm: r,
                steps: DEFAULT_CIRCLE_STEPS,
                flag20: true,
            }],
        },
        CanvasLayer {
            header: path_layer_header_at(
                3,
                1,
                true,
                engrave_params_from_layer_smin_smax(0.0, 20.0, 18000.0),
            ),
            geom: vec![
                CanvasGeom::Polyline {
                    pts_mm: vec![
                        (36.306, 72.612),
                        (72.612, 128.791),
                        (0.0, 128.791),
                        (36.306, 72.612),
                    ],
                    flag20: false,
                },
                // SVG is fill:none — KB hatch is sparse sample, not vendor ~870-seg fill.
                CanvasGeom::Hatch {
                    segs_mm: vec![((10.0, 90.0), (60.0, 90.0))],
                },
            ],
        },
    ];

    let bytes = build_job_out_from_canvas("KBCT", &layers).expect("emit");
    let out = std::env::args().nth(1).unwrap_or_else(|| {
        r"E:\autolaser\rea-work\tl410-protocol\ground-truth\circle-triangle\kb-circle-triangle-save.out"
            .into()
    });
    std::fs::write(&out, &bytes).expect("write");
    let (name, w, h) =
        kizamubeam_core::topwisdom_body::inspect_out_file(&bytes).expect("inspect");
    println!(
        "wrote {out} ({} bytes) name={name:?} extents={w:.3}×{h:.3} mm",
        bytes.len()
    );
}
