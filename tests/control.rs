// Compare the original Stage 4 sphere intersection to the marching path.
#[test]
fn same_silhouette() {
    let mut masks = Vec::new();
    for view in ["analytic", "sphere"] {
        let path = std::env::temp_dir().join(format!("cs116a-{}-{view}.png", std::process::id()));
        let status = std::process::Command::new(env!("CARGO_BIN_EXE_renderer-project"))
            .args([view, "128", "1", "base"])
            .arg(&path)
            .status()
            .unwrap();
        assert!(status.success());
        let img = image::open(&path).unwrap().to_rgb8();
        assert_eq!(img.dimensions(), (128, 96));
        masks.push(img.pixels().map(|p| p[0] == p[1]).collect::<Vec<_>>());
        std::fs::remove_file(path).unwrap();
    }
    let count = masks[0].iter().filter(|&&hit| hit).count();
    assert!((3000..5500).contains(&count));
    let different = masks[0]
        .iter()
        .zip(&masks[1])
        .filter(|(a, b)| a != b)
        .count();
    assert!(different < 90, "{different} pixels changed");
}
