//! Optional system-font service. A program supplies its own labels, styles
//! and UI. The service returns tight, double-resolution bounds in atlas units.
use crate::plan::*;
use fontdue::{
    Font, FontSettings,
    layout::{CoordinateSystem, Layout, LayoutSettings, TextStyle},
};
use std::{env, fs, path::PathBuf};
const SIZE: usize = 2048;
fn load(name: &str) -> Result<Font, String> {
    let root = PathBuf::from(env::var_os("SystemRoot").ok_or("missing Windows directory")?);
    let bytes = fs::read(root.join("Fonts").join(name)).map_err(|e| format!("{name}: {e}"))?;
    Font::from_bytes(bytes, FontSettings::default()).map_err(String::from)
}
pub fn build(memory: &mut Memory) -> Result<Vec<u8>, String> {
    let Some(slot) = METRICS else {
        return Ok(vec![]);
    };
    let faces = [load("segoeui.ttf")?, load("seguisb.ttf")?];
    let mut atlas = vec![0u8; SIZE * SIZE];
    let mut layout = Layout::new(CoordinateSystem::PositiveYDown);
    let (mut x, mut y, mut row) = (2, 2, 0);
    for (i, &(s, size, bold)) in LABELS.iter().enumerate() {
        layout.reset(&LayoutSettings::default());
        layout.append(
            &faces,
            &TextStyle::new(s, (size * 2) as f32, usize::from(bold)),
        );
        let glyphs = layout.glyphs();
        let ink = || glyphs.iter().filter(|g| g.width != 0 && g.height != 0);
        let x0 = ink()
            .map(|g| g.x as i32)
            .min()
            .ok_or("label has no visible glyphs")?;
        let y0 = ink().map(|g| g.y as i32).min().unwrap();
        let w = (ink().map(|g| g.x as i32 + g.width as i32).max().unwrap() - x0) as usize;
        let h = (ink().map(|g| g.y as i32 + g.height as i32).max().unwrap() - y0) as usize;
        if x + w + 2 > SIZE {
            x = 2;
            y += row + 4;
            row = 0;
        }
        if x + w + 2 > SIZE || y + h + 2 > SIZE {
            return Err("font atlas limit".into());
        }
        put(
            &mut memory[slot],
            i * 4,
            &[x as i32, y as i32, w as i32, h as i32],
        );
        for g in ink() {
            let (_, alpha) = faces[g.font_index].rasterize_config(g.key);
            let left = x + (g.x as i32 - x0) as usize;
            let top = y + (g.y as i32 - y0) as usize;
            for (j, src) in alpha.chunks_exact(g.width).enumerate() {
                let offset = (top + j) * SIZE + left;
                for (d, a) in atlas[offset..offset + g.width].iter_mut().zip(src) {
                    *d = (*d).max(*a);
                }
            }
        }
        row = row.max(h);
        x += w + 4;
    }
    Ok(atlas)
}
