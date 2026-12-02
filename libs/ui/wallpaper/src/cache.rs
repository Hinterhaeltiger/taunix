//! PNG files, the per-seed cache and the chosen seed (device only).
use crate::*;
use std::path::{Path, PathBuf};

pub fn write_png(img: &Image, path: &Path) -> std::io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
    let mut e = png::Encoder::new(f, img.w as u32, img.h as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.set_compression(png::Compression::Fast);
    e.set_adaptive_filter(png::AdaptiveFilterType::NonAdaptive);
    e.set_filter(png::FilterType::Sub);
    let mut wr = e.write_header().map_err(std::io::Error::other)?;
    wr.write_image_data(&img.rgb).map_err(std::io::Error::other)?;
    wr.finish().map_err(std::io::Error::other)?;
    std::fs::rename(&tmp, path)
}

/// Read a PNG written by `write_png` (or any 8-bit RGB/RGBA PNG) as RGB8.
pub fn read_png(path: &Path) -> std::io::Result<Image> {
    let mut dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path)?));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = dec.read_info().map_err(std::io::Error::other)?;
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).map_err(std::io::Error::other)?;
    let (w, h) = (info.width as usize, info.height as usize);
    let rgb = match info.color_type {
        png::ColorType::Rgb => {
            buf.truncate(w * h * 3);
            buf
        }
        png::ColorType::Rgba => buf.chunks_exact(4).take(w * h).flat_map(|p| [p[0], p[1], p[2]]).collect(),
        png::ColorType::Grayscale => buf.iter().take(w * h).flat_map(|v| [*v, *v, *v]).collect(),
        png::ColorType::GrayscaleAlpha => buf.chunks_exact(2).take(w * h).flat_map(|p| [p[0], p[0], p[0]]).collect(),
        png::ColorType::Indexed => return Err(std::io::Error::other("indexed PNG not expanded")),
    };
    Ok(Image { w, h, rgb })
}

// ---------------------------------------------------------------- cache

/// Blur strength of the glass twin (full-size px).
pub const BLUR_SIGMA: f32 = 44.0;

#[derive(Clone, Debug)]
pub struct Wallpaper {
    pub seed: u64,
    pub sharp: PathBuf,
    pub blur: PathBuf,
    pub palette: Palette,
    pub scheme: Scheme,
}

pub fn cache_dir() -> PathBuf {
    taunus_core::paths::cache_dir().join("wallpaper")
}

fn palette_json(p: &Palette, s: &Scheme) -> serde_json::Value {
    serde_json::json!({
        "hue": p.hue, "bg": hex(p.bg), "trio": p.trio.iter().map(|c| hex(*c)).collect::<Vec<_>>(), "weights": p.weights,
        "accent": hex(s.accent), "on_accent": hex(s.on_accent), "background": hex(s.background),
        "surface": hex(s.surface), "surface_high": hex(s.surface_high),
    })
}

/// Render (or reuse) the wallpaper for `seed` at w×h in `dir`.
pub fn ensure_in(dir: &Path, seed: u64, w: usize, h: usize) -> std::io::Result<Wallpaper> {
    let stem = format!("{seed}-{w}x{h}");
    let (sharp, blur, meta) = (dir.join(format!("{stem}.png")), dir.join(format!("{stem}-blur.png")), dir.join(format!("{stem}.json")));
    let palette = palette(&mut Rng::new(seed));
    let scheme = scheme(&palette);
    if !(sharp.exists() && blur.exists() && meta.exists()) {
        std::fs::create_dir_all(dir)?;
        let (img, _) = render(seed, w, h);
        let b = blurred(&img, BLUR_SIGMA);
        let (a, c) = rayon::join(|| write_png(&img, &sharp), || write_png(&b, &blur));
        a.and(c)?;
        taunus_core::paths::write_atomic(&meta, palette_json(&palette, &scheme).to_string().as_bytes(), None)?;
    }
    Ok(Wallpaper { seed, sharp, blur, palette, scheme })
}

pub fn ensure(seed: u64, w: usize, h: usize) -> std::io::Result<Wallpaper> {
    ensure_in(&cache_dir(), seed, w, h)
}

/// The colours of `seed` without rendering anything (microseconds): UI colours can change before
/// the image is there.
pub fn scheme_of(seed: u64) -> Scheme {
    scheme(&palette(&mut Rng::new(seed)))
}

/// Sharp and blurred image of `seed`: from the cache, or rendered and returned straight away while a
/// thread writes the cache files (the palette json last, so [`rendered`] only sees complete sets).
pub fn images(seed: u64, w: usize, h: usize) -> std::io::Result<(Wallpaper, Image, Image)> {
    let dir = cache_dir();
    let stem = format!("{seed}-{w}x{h}");
    let (sharp, blur, meta) = (dir.join(format!("{stem}.png")), dir.join(format!("{stem}-blur.png")), dir.join(format!("{stem}.json")));
    let palette = palette(&mut Rng::new(seed));
    let scheme = scheme(&palette);
    let wp = Wallpaper { seed, sharp: sharp.clone(), blur: blur.clone(), palette: palette.clone(), scheme: scheme.clone() };
    if sharp.exists() && blur.exists() && meta.exists() {
        let (a, b) = rayon::join(|| read_png(&sharp), || read_png(&blur));
        return Ok((wp, a?, b?));
    }
    let (img, _) = render(seed, w, h);
    let b = blurred(&img, BLUR_SIGMA);
    let (ic, bc) = (img.clone(), b.clone());
    std::thread::spawn(move || {
        let write = || -> std::io::Result<()> {
            std::fs::create_dir_all(&dir)?;
            let (a, c) = rayon::join(|| write_png(&ic, &sharp), || write_png(&bc, &blur));
            a.and(c)?;
            taunus_core::paths::write_atomic(&meta, palette_json(&palette, &scheme).to_string().as_bytes(), None)
        };
        if let Err(e) = write() {
            eprintln!("wallpaper {seed}: cache: {e}");
        }
    });
    Ok((wp, img, b))
}

/// The wallpaper of `seed` is in the cache (any size).
pub fn rendered(seed: u64) -> bool {
    let prefix = format!("{seed}-");
    std::fs::read_dir(cache_dir())
        .map(|rd| rd.flatten().any(|e| e.file_name().to_str().is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".json"))))
        .unwrap_or(false)
}

/// The wallpaper seed chosen in Settings (settings.json "wallpaper_seed"); picks and saves a new
/// one if none is set.
pub fn current_seed() -> u64 {
    let s = taunus_core::settings::Settings::load();
    match s.get("wallpaper_seed").and_then(|v| v.as_u64()) {
        Some(v) => v,
        None => new_seed(),
    }
}

/// Pick a fresh random seed and store it ("New wallpaper").
pub fn new_seed() -> u64 {
    let mut b = [0u8; 4];
    let seed = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut b))
        .map(|_| u32::from_le_bytes(b) as u64 % 1_000_000)
        .unwrap_or_else(|_| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_micros() as u64 % 1_000_000));
    let _ = taunus_core::settings::Settings::save([("wallpaper_seed".to_string(), serde_json::Value::from(seed))]);
    seed
}

/// [`prune`] once the cache files of `keep` are written (they are written after [`images`] returns).
pub fn prune_later(keep: u64) {
    std::thread::spawn(move || {
        for _ in 0..100 {
            if rendered(keep) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        prune(keep);
    });
}

/// Delete cached renders except `keep` (any size).
pub fn prune(keep: u64) {
    let prefix = format!("{keep}-");
    if let Ok(rd) = std::fs::read_dir(cache_dir()) {
        for e in rd.flatten() {
            if !e.file_name().to_string_lossy().starts_with(&prefix) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_per_seed() {
        let (a, pa) = render(7, 160, 100);
        let (b, pb) = render(7, 160, 100);
        let (c, _) = render(8, 160, 100);
        assert!(a.rgb == b.rgb && pa == pb);
        assert!(a.rgb != c.rgb);
    }

    #[test]
    fn scheme_contrast() {
        for seed in 0..200 {
            let p = palette(&mut Rng::new(seed));
            let s = scheme(&p);
            assert!(contrast(s.accent, s.surface_high) >= 4.5, "seed {seed}: {}", hex(s.accent));
            assert!(contrast(s.on_accent, s.accent) >= 4.5, "seed {seed}");
        }
    }

    #[test]
    fn blur_keeps_flat_planes_and_mass() {
        let (w, h) = (50, 40);
        let mut a = vec![0.7f32; w * h];
        gauss(&mut a, w, h, 6.0);
        assert!(a.iter().all(|v| (v - 0.7).abs() < 1e-5));
        let mut d = vec![0.0f32; w * h];
        d[20 * w + 25] = 1.0;
        gauss(&mut d, w, h, 3.0);
        let s: f32 = d.iter().sum();
        assert!((s - 1.0).abs() < 1e-3, "{s}");
        assert!(d[20 * w + 25] > d[20 * w + 30] && d[20 * w + 30] > 0.0);
    }

    #[test]
    fn cache_round_trip() {
        let d = std::env::temp_dir().join(format!("taunus-wp-test-{}", std::process::id()));
        let wp = ensure_in(&d, 3, 128, 80).unwrap();
        assert!(wp.sharp.exists() && wp.blur.exists());
        let (img, _) = render(3, 128, 80);
        assert!(read_png(&wp.sharp).unwrap().rgb == img.rgb);
        assert_eq!(read_png(&wp.blur).unwrap().w, 64);
        let t = std::fs::metadata(&wp.sharp).unwrap().modified().unwrap();
        let again = ensure_in(&d, 3, 128, 80).unwrap();
        assert_eq!(std::fs::metadata(&again.sharp).unwrap().modified().unwrap(), t);
        let _ = std::fs::remove_dir_all(d);
    }
}
