fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let ico = build_ico();
        let out_dir = std::env::var("OUT_DIR").unwrap();
        let ico_path = std::path::Path::new(&out_dir).join("icon.ico");
        std::fs::write(&ico_path, &ico).unwrap();

        let mut res = winres::WindowsResource::new();
        res.set_icon(ico_path.to_str().unwrap());
        res.compile().unwrap();
    }
}

// ── ICO 생성 (16 / 32 / 48 세 가지 크기) ───────────────────
fn build_ico() -> Vec<u8> {
    let sizes: &[u32] = &[16, 32, 48];
    let pngs: Vec<Vec<u8>> = sizes
        .iter()
        .map(|&s| encode_png(draw_clock(s).as_slice(), s, s))
        .collect();

    let count = sizes.len();
    let header_size = 6 + count * 16;
    let mut ico = Vec::new();

    // ICO 헤더
    ico.extend_from_slice(&[0u8, 0, 1, 0]);
    ico.extend_from_slice(&(count as u16).to_le_bytes());

    // ICONDIRENTRY 목록
    let mut offset = header_size as u32;
    for (i, png) in pngs.iter().enumerate() {
        ico.push(sizes[i] as u8);
        ico.push(sizes[i] as u8);
        ico.push(0); // color count
        ico.push(0); // reserved
        ico.extend_from_slice(&[1u8, 0]); // planes
        ico.extend_from_slice(&[32u8, 0]); // bit depth
        ico.extend_from_slice(&(png.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += png.len() as u32;
    }

    for png in &pngs {
        ico.extend_from_slice(png);
    }
    ico
}

// ── 시계 아이콘 RGBA 픽셀 생성 ──────────────────────────────
fn draw_clock(size: u32) -> Vec<u8> {
    let mut px = vec![0u8; (size * size * 4) as usize];
    let cx = size as f32 / 2.0;
    let cy = size as f32 / 2.0;
    let face_r = size as f32 / 2.0 - 0.5;
    let s = size as f32 / 32.0; // 크기 스케일

    // 파란 원형 시계 판
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            if (dx * dx + dy * dy).sqrt() <= face_r {
                set(&mut px, size, x, y, [70, 130, 220, 255]);
            }
        }
    }

    // 시계 판 테두리 (약간 어두운 테두리)
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            if d > face_r - 1.5 * s && d <= face_r {
                set(&mut px, size, x, y, [45, 95, 180, 255]);
            }
        }
    }

    // 눈금 (12, 3, 6, 9시)
    for &deg in &[0.0f32, 90.0, 180.0, 270.0] {
        let a = deg.to_radians();
        let outer = face_r - 1.5 * s;
        let inner = face_r - 4.0 * s;
        line(&mut px, size, cx + a.sin() * inner, cy - a.cos() * inner,
             cx + a.sin() * outer, cy - a.cos() * outer, [220, 235, 255, 200], s);
    }

    // 시침 (10시 방향 = 300°)
    let ha = 300.0f32.to_radians();
    line(&mut px, size, cx, cy,
         cx + ha.sin() * 7.0 * s, cy - ha.cos() * 7.0 * s,
         [255, 255, 255, 255], 2.2 * s);

    // 분침 (2시 방향 = 60°)
    let ma = 60.0f32.to_radians();
    line(&mut px, size, cx, cy,
         cx + ma.sin() * 10.0 * s, cy - ma.cos() * 10.0 * s,
         [255, 255, 255, 255], 1.6 * s);

    // 중심 점
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            if (dx * dx + dy * dy).sqrt() <= 2.2 * s {
                set(&mut px, size, x, y, [255, 255, 255, 255]);
            }
        }
    }

    px
}

fn set(px: &mut [u8], size: u32, x: u32, y: u32, c: [u8; 4]) {
    let i = (y * size + x) as usize * 4;
    px[i..i + 4].copy_from_slice(&c);
}

fn line(px: &mut [u8], size: u32, x0: f32, y0: f32, x1: f32, y1: f32, c: [u8; 4], thickness: f32) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt();
    let steps = (len * 4.0) as usize + 2;
    let half = thickness / 2.0;
    let r = (half.ceil() as i32) + 1;

    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let px_ = x0 + t * dx;
        let py_ = y0 + t * dy;
        for oy in -r..=r {
            for ox in -r..=r {
                if ((ox * ox + oy * oy) as f32).sqrt() <= half {
                    let nx = (px_ + ox as f32) as i32;
                    let ny = (py_ + oy as f32) as i32;
                    if nx >= 0 && ny >= 0 && nx < size as i32 && ny < size as i32 {
                        set(px, size, nx as u32, ny as u32, c);
                    }
                }
            }
        }
    }
}

// ── PNG 인코딩 (image 크레이트 사용) ─────────────────────────
fn encode_png(rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
    use image::{DynamicImage, RgbaImage, Rgba};
    let img = RgbaImage::from_fn(width, height, |x, y| {
        let i = (y * width + x) as usize * 4;
        Rgba([rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]])
    });
    let mut buf = Vec::new();
    DynamicImage::ImageRgba8(img)
        .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .unwrap();
    buf
}
