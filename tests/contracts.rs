use aster::*;
#[test]
fn navigation() {
    let mut c = Camera::default();
    c.input(0.2, 0.1, 2.);
    assert_eq!(c.zoom, 2.);
    assert!(c.pitch > 0. && c.yaw != 0.);
    c.input(1000., 500., 100.);
    assert_eq!(c.zoom, 12.);
    assert!(c.pitch <= 1.571 && c.yaw.abs() <= 3.142);
    c.input(0., 0., 0.001);
    assert_eq!(c.zoom, 1.);
    c.input(f32::NAN, 0., f32::INFINITY);
    assert!(c.yaw.is_finite() && c.zoom == 1.);
}
#[test]
fn budget() {
    let mut q = Budget::default();
    for _ in 0..100 {
        q.tick(16.67);
    }
    assert_eq!(q.percent, 100);
    for _ in 0..300 {
        q.tick(33.);
    }
    assert!((55..=85).contains(&q.percent));
    for _ in 0..600 {
        q.tick(16.);
    }
    assert_eq!(q.percent, 100);
}
#[test]
fn world() {
    let a = bake(128, 64, 7);
    assert_eq!(a.len(), 128 * 64 * 4);
    assert_eq!(a, bake(128, 64, 7));
    assert_ne!(a, bake(128, 64, 8));
    let land = a.chunks_exact(4).filter(|p| p[1] >= p[2]).count();
    assert!((900..6800).contains(&land));
    for row in a.chunks_exact(512) {
        let seam = (row[0] as i32 - row[508] as i32).abs();
        assert!(seam < 235);
    }
}

#[test]
fn relief_layers() {
    let data = relief(128, 64, 734);
    assert_eq!(data.len(), 128 * 64 * 2);
    let heights: Vec<_> = data.iter().step_by(2).copied().collect();
    assert!(heights.iter().any(|&h| h < 80));
    assert!(heights.iter().any(|&h| h > 200));
    assert_eq!(data, relief(128, 64, 734));
    for j in 0..32 {
        let t = j as f32 / 32.;
        assert_eq!(ridge(0., t), ridge(1., t));
        assert_eq!(ridge(t, 0.), ridge(t, 1.));
    }
    assert_ne!(ridge(0.1, 0.3), ridge(0.7, 0.6));
}
