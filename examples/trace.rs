//! Regenerate the centerlines with cargo run --release --example trace.
//! Only the resulting paths are embedded in the application.
use std::io::{BufWriter, Write};

fn main() -> std::io::Result<()> {
    let source = image::open("assets/reading.png").unwrap().into_luma8();
    let (w, h) = (source.width() * 2, source.height() * 2);
    let gray = image::imageops::resize(&source, w, h, image::imageops::FilterType::CatmullRom);
    let stride = w as usize + 2;
    let mut ink = vec![0u8; stride * (h as usize + 2)];
    let mut active = Vec::new();
    for (x, y, p) in gray.enumerate_pixels() {
        if p[0] < 168 {
            let i = (y as usize + 1) * stride + x as usize + 1;
            ink[i] = 1;
            active.push(i);
        }
    }
    let ring = |i: usize| {
        [
            i - stride,
            i - stride + 1,
            i + 1,
            i + stride + 1,
            i + stride,
            i + stride - 1,
            i - 1,
            i - stride - 1,
        ]
    };
    // Zhang-Suen thinning preserves connected strokes while stripping both edges.
    loop {
        let before = active.len();
        for phase in [0, 4] {
            let mut remove = Vec::new();
            for &i in &active {
                let p = ring(i).map(|k| ink[k]);
                if !(2..=6).contains(&p.iter().sum::<u8>()) {
                    continue;
                }
                let transitions = (0..8).filter(|&j| p[j] == 0 && p[(j + 1) % 8] != 0).count();
                let [a, b, c, d] = [0, 2, 4, 6].map(|j| p[(j + phase) % 8]);
                if transitions == 1 && a * b * c == 0 && b * c * d == 0 {
                    remove.push(i)
                }
            }
            for i in remove {
                ink[i] = 0
            }
            active.retain(|&i| ink[i] != 0);
        }
        if active.len() == before {
            break;
        }
    }
    // Trace chains between junctions, avoiding diagonal shortcuts across corners.
    let mut edges = vec![0u8; ink.len()];
    for &i in &active {
        let r = ring(i);
        for j in 0..8 {
            if ink[r[j]] != 0 && (j % 2 == 0 || ink[r[j - 1]] + ink[r[(j + 1) % 8]] == 0) {
                edges[i] |= 1 << j
            }
        }
    }
    let mut out = BufWriter::new(std::fs::File::create("assets/reading.lines")?);
    let degree: Vec<_> = edges.iter().map(|x| x.count_ones()).collect();
    for loops in [false, true] {
        for &start in &active {
            if (degree[start] == 2) != loops {
                continue;
            }
            while edges[start] != 0 {
                let mut i = start;
                let mut path = Vec::new();
                loop {
                    path.push(((i % stride) as f32 - 0.5, (i / stride) as f32 - 0.5));
                    if edges[i] == 0 || i != start && degree[i] != 2 {
                        break;
                    }
                    let j = edges[i].trailing_zeros() as usize;
                    edges[i] &= !(1 << j);
                    i = ring(i)[j];
                    edges[i] &= !(1 << ((j + 4) % 8));
                }
                if path.len() < 4 && (degree[start] == 1 || degree[i] == 1) {
                    continue;
                }
                // Smooth raster stair steps; keep shared junctions fixed.
                for _ in 0..32 {
                    let mut left = path[0];
                    for j in 1..path.len() - 1 {
                        let (x, y) = path[j];
                        let right = path[j + 1];
                        path[j] = (
                            (left.0 + 2. * x + right.0) * 0.25,
                            (left.1 + 2. * y + right.1) * 0.25,
                        );
                        left = (x, y);
                    }
                }
                let last = path.len() - 1;
                // Pairs of normalized u16 coordinates, terminated by (65535,65535).
                for (j, (x, y)) in path.into_iter().enumerate() {
                    if j % 3 != 0 && j != last {
                        continue;
                    }
                    for v in [x / w as f32, y / h as f32] {
                        out.write_all(&((v * 65534.).round() as u16).to_le_bytes())?
                    }
                }
                out.write_all(&[255; 4])?;
            }
        }
    }
    out.flush()
}
