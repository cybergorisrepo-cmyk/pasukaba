//! cargo run -p pasukaba-core --release --example demo -- photo.jpg [spec-id] [out-dir]
use pasukaba_core::{checks, detect, export, geom, load, sheet::Paper, Spec};

fn main() {
    let mut a = std::env::args().skip(1);
    let path = a.next().expect("photo path");
    let spec = Spec::by_id(&a.next().unwrap_or("us-passport".into())).expect("spec id");
    let out = std::path::PathBuf::from(a.next().unwrap_or(".".into()));
    let l = load::load_bytes(&std::fs::read(&path).unwrap()).unwrap();
    let faces = detect::find_faces(&l.image);
    let (marks, n) = detect::auto_marks(&l.image);
    println!("faces={n} {:?} marks={marks:?}", faces.first());
    let c = geom::compose(&l.image, spec, &marks, 300.0);
    let res = checks::run(&checks::Input {
        spec,
        composed: &c,
        faces: Some(n),
        tilt_deg: marks.tilt_deg(),
        taken: l.taken.as_deref(),
        today: Some("2026-12-14"),
        dpi: 300.0,
    });
    println!("checks: {res:?}");
    c.image.save(out.join("photo.png")).unwrap();
    let s = export::sheet(
        &l.image,
        spec,
        &marks,
        Paper::default_for(spec),
        99,
        export::SheetFormat::Png,
        "Print at 100% (Actual size). This line must measure 1 inch.",
    );
    std::fs::write(out.join("sheet.png"), s).unwrap();
}
