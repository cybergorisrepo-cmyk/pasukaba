//! End-to-end on a real (public-domain) portrait.
use pasukaba_core::{checks, detect, export, geom, load, CheckId, Spec};

fn photo() -> load::Loaded {
    load::load_bytes(include_bytes!("fixtures/astronaut.png")).unwrap()
}

#[test]
fn finds_the_face_and_frames_the_head() {
    let l = photo();
    let faces = detect::find_faces(&l.image);
    assert_eq!(faces.len(), 1, "{faces:?}");
    let (m, _) = detect::auto_marks(&l.image);
    // Hand-measured: top of hair ~y 15, chin ~y 185, centre ~x 222.
    assert!((m.crown.y - 15.0).abs() < 25.0, "{m:?}");
    assert!((m.chin.y - 185.0).abs() < 25.0, "{m:?}");
    assert!((m.crown.x - 222.0).abs() < 15.0, "{m:?}");
    assert!(m.tilt_deg().abs() < 1.0);
}

#[test]
fn small_photo_is_called_out_honestly() {
    let l = photo();
    let (m, n) = detect::auto_marks(&l.image);
    let spec = Spec::by_id("us-passport").unwrap();
    let c = geom::compose(&l.image, spec, &m, 300.0);
    let r = checks::run(&checks::Input {
        spec,
        composed: &c,
        faces: Some(n),
        tilt_deg: m.tilt_deg(),
        taken: None,
        today: None,
        dpi: 300.0,
    });
    let ids: Vec<_> = r.iter().map(|c| c.id).collect();
    // 512 px photo blown up to 2 inches: must not pretend to be fine.
    assert!(ids.contains(&CheckId::VeryLowResolution), "{ids:?}");
    assert!(ids.contains(&CheckId::FaceFound));
    // Still makes the files.
    let (img, bytes) = export::digital(&l.image, spec, &m);
    assert_eq!(img.width(), 1200);
    assert!(!bytes.is_empty());
}
