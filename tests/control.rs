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

#[test]
fn default_demo_needs_no_external_assets() {
    let dir = std::env::temp_dir().join(format!("cs116a-default-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_renderer-project"))
        .args(["bulb", "64", "1"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let png = dir.join("preview.png");
    let dimensions = image::image_dimensions(&png).ok();
    if png.exists() {
        std::fs::remove_file(png).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("bulb soft"));
    assert_eq!(dimensions, Some((64, 48)));
}
