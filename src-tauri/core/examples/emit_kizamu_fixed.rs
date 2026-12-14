fn main() {
    use kizamubeam_core::topwisdom_geom::{
        build_job_out_from_canvas, path_layer_header_at, CanvasGeom, CanvasLayer, DEFAULT_CIRCLE_STEPS,
    };
    use kizamubeam_core::topwisdom_body::ScaffoldCutParams;
    // Job-local mm matching failed kizamu.out / Inkscape SVG (bbox origin).
    let circle = CanvasLayer {
        header: path_layer_header_at(2, 0, false, ScaffoldCutParams::default()),
        geom: vec![CanvasGeom::Circle {
            cx_mm: 86.246,
            cy_mm: 104.287,
            r_mm: 36.306,
            steps: DEFAULT_CIRCLE_STEPS,
            flag20: true,
        }],
            hatch_pitch_mm: None,
        };
    let tri = CanvasLayer {
        header: path_layer_header_at(3, 1, false, ScaffoldCutParams::default()),
        geom: vec![CanvasGeom::Polyline {
            pts_mm: vec![
                (29.201, 50.578),
                (43.803, 25.289),
                (58.403, 0.0),
                (29.201, 0.0),
                (0.0, 0.0),
                (14.601, 25.289),
                (29.201, 50.578),
            ],
            flag20: true,
        }],
            hatch_pitch_mm: None,
        };
    let bytes = build_job_out_from_canvas("KIZAMU", &[circle, tri]).expect("emit");
    let out = std::env::args().nth(1).unwrap_or_else(|| "KIZAMU-fixed.out".into());
    std::fs::write(&out, &bytes).expect("write");
    println!("wrote {} ({} bytes)", out, bytes.len());
}
