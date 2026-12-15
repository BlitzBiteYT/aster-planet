use aster::*;
#[test]
fn navigation() {
    let mut c = Camera::default();
    c.input(0.2, 0.1, 2.);
    assert_eq!(c.zoom, 2.);
    assert!(c.pitch > 0. && c.yaw != 0.);
    c.input(1000., 500., 1000.);
    assert_eq!(c.zoom, 512.);
    assert!(c.pitch.abs() <= std::f32::consts::FRAC_PI_2 && c.yaw.abs() <= std::f32::consts::PI);
    c.input(0., 0., 0.001);
    assert_eq!(c.zoom, 1.);
    c.input(f32::NAN, 0., f32::INFINITY);
    assert!(c.yaw.is_finite() && c.zoom == 1.);
}
#[test]
fn stationary_camera_preserves_waypoint_precision() {
    let mut camera = Camera {
        heading: -0.12,
        yaw: -5400. / 100000.,
        pitch: 2880. / 100000.,
        zoom: 512.,
    };
    let pose = [camera.heading, camera.yaw, camera.pitch];
    camera.input(0., 0., 1.);
    assert_eq!([camera.heading, camera.yaw, camera.pitch], pose);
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

#[test]
fn landing() {
    let mut c = Camera::default();
    let mut last = f32::INFINITY;
    for z in 12..=512 {
        c.zoom = z as f32;
        let (eye, angle) = c.descent();
        assert!(eye >= 2. && eye <= last);
        assert!((-0.14..=std::f32::consts::FRAC_PI_2).contains(&angle));
        last = eye;
    }
    assert!((last - 2.).abs() < 0.01);
    c.input(0.35, 0., 1.);
    assert!(c.heading.abs() > 0.5);
    let old = (c.pitch, c.yaw);
    c.input(0., 0.5, 1.);
    assert_ne!(old, (c.pitch, c.yaw));
}
#[test]
fn bounded_grid() {
    for n in [64, 96, 160] {
        let indices = grid(n);
        assert_eq!(indices.len(), 6 * n * n);
        assert!(indices.iter().all(|&v| (v as usize) < (n + 1) * (n + 1)));
        for tri in indices.chunks_exact(3) {
            let [a, b, c] = [tri[0] as i32, tri[1] as i32, tri[2] as i32];
            let w = n as i32 + 1;
            assert_eq!(
                ((b % w - a % w) * (c / w - a / w) - (c % w - a % w) * (b / w - a / w)).abs(),
                1
            );
        }
    }
}

#[test]
fn archipelago() {
    let shore = island(0., 0., 734);
    assert!((0.0..6.).contains(&shore));
    assert!(island(0., 400., 734) < -1.);
    assert!(island(-150., 2800., 734) > 1050.);
    assert_ne!(island(400., 2600., 734), island(400., 2600., 12));
    for z in -40..40 {
        let a = island(200., z as f32 * 80., 734);
        assert!(a.is_finite() && a < 2400.);
    }
}
#[test]
fn solar_cycle() {
    let mut clock = Solar::default();
    let day = clock.sun();
    assert!(day[1] > 0.35);
    clock.advance(1.);
    assert_ne!(day, clock.sun());
    for (index, range) in [
        (0, 0.35..1.),
        (1, 0.02..0.35),
        (2, -0.18..0.),
        (3, -1.1..-0.2),
        (4, 0.02..0.15),
    ] {
        clock.select(index);
        let s = clock.sun();
        assert!(range.contains(&s[1]));
        assert!((s.iter().map(|v| v * v).sum::<f32>() - 1.).abs() < 1e-4);
    }
}

#[test]
fn fixed_terrain_rings() {
    for n in [76, 48] {
        let indices = rings(n, 10);
        let ring = n * n * 3 / 4;
        assert_eq!(indices.len(), 6 * (n * n + 9 * ring));
        for tri in indices.chunks_exact(3) {
            let layer = tri[0] as usize / ((n + 1) * (n + 1));
            assert!(layer < 10);
            assert!(tri
                .iter()
                .all(|&v| v as usize / ((n + 1) * (n + 1)) == layer));
            if layer > 0 {
                let x = tri.iter().map(|i| *i as usize % (n + 1)).min().unwrap();
                let y = tri
                    .iter()
                    .map(|i| *i as usize / (n + 1) % (n + 1))
                    .min()
                    .unwrap();
                assert!(!(n / 4..3 * n / 4).contains(&x) || !(n / 4..3 * n / 4).contains(&y));
            }
        }
    }
}
