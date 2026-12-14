//! Writes the spec numbers the Android unit tests compare against:
//! `cargo run -p pasukaba-core --example spec_fixture > android/app/src/test/resources/specs.txt`
use pasukaba_core::sheet::{plan, Paper};
use pasukaba_core::spec::SPECS;

fn main() {
    for s in SPECS {
        let (w, h) = s.pixels(300.0);
        println!(
            "{} {} {} {:.3} {:.3} {:.3}",
            s.id,
            w,
            h,
            s.head_target_mm(),
            s.crown_top_mm(),
            s.width_mm
        );
        for (i, paper) in Paper::ALL.iter().enumerate() {
            let p = plan(s, *paper, 99);
            println!(
                "sheet {} {} {} {:.1} {:.1}",
                s.id,
                i,
                p.slots.len(),
                p.page_w,
                p.page_h
            );
        }
    }
}
