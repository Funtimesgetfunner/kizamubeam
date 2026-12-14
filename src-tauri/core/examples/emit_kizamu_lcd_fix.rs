//! Emit LCD-proven KIZAMU Save layout (a1 + e0 zeros + c5 pad) — circle, or circle+triangle.
//!
//! Store-only. Start stays gated.
//!
//! ```text
//! cargo run -p kizamubeam-core --example emit_kizamu_lcd_fix -- [out-path] [--triangle]
//! ```

fn main() {
    use kizamubeam_core::topwisdom::decode;
    use kizamubeam_core::topwisdom_geom::{
        build_job_out_from_canvas, e0_11_for_layer, panel_lcd_cut_params, CanvasGeom, CanvasLayer,
        DEFAULT_CIRCLE_STEPS,
    };
    use kizamubeam_core::topwisdom_body::LayerHeaderSpec;

    let mut out = r"E:\autolaser\rea-work\tl410-protocol\ground-truth\circle-triangle\KIZAMU-lcd.out"
        .to_string();
    let mut with_triangle = false;
    for a in std::env::args().skip(1) {
        if a == "--triangle" {
            with_triangle = true;
        } else if !a.starts_with('-') {
            out = a;
        }
    }

    let lcd = panel_lcd_cut_params();
    let circle = CanvasLayer {
        header: LayerHeaderSpec {
            cd_sub: 0,
            e0_11: [0u8; 8],
            cut: lcd,
        },
        geom: vec![CanvasGeom::Circle {
            // Tzoutput placement when paired with triangle; solo uses same centre/r.
            cx_mm: 36.306,
            cy_mm: 36.306,
            r_mm: 36.306,
            steps: DEFAULT_CIRCLE_STEPS,
            flag20: true,
        }],
            hatch_pitch_mm: None,
        };

    let bytes = if with_triangle {
        let tri = CanvasLayer {
            header: LayerHeaderSpec {
                cd_sub: 0,
                e0_11: e0_11_for_layer(1, 1),
                cut: lcd,
            },
            geom: vec![CanvasGeom::Polyline {
                pts_mm: vec![
                    (36.306, 72.612),
                    (72.612, 128.791),
                    (0.0, 128.791),
                    (36.306, 72.612),
                ],
                // Cut-flagged for LCD (bare 81 blanked on panel).
                flag20: true,
            }],
            hatch_pitch_mm: None,
        };
        build_job_out_from_canvas("KIZAMU", &[circle, tri]).expect("emit")
    } else {
        build_job_out_from_canvas("KIZAMU", &[circle]).expect("emit")
    };

    // OutFile::new now stamps c5 00 00; decode→re-encode not needed.
    let got = decode(&bytes).expect("decode");
    assert_eq!(&got.header[0x1d..0x20], &[0xc5, 0x00, 0x00], "c5 pad");
    assert_eq!(got.filename(), "KIZAMU");
    std::fs::write(&out, &bytes).expect("write");
    println!(
        "wrote {out} ({} bytes) triangle={} c5_pad=yes e0_11_first=zeros",
        bytes.len(),
        with_triangle
    );
}
