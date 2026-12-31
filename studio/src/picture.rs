use std::{fs::File, io::BufWriter};

/// BGRA pixels, premultiplied, top row first.
pub struct Picture { pub w: usize, pub h: usize, pub px: Vec<u32> }

impl Picture {
    pub fn new(w: usize, h: usize, color: u32) -> Picture { Picture { w, h, px: vec![color; w * h] } }
    pub fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, color: u32) { for r in y..y + h { self.px[r * self.w + x..][..w].fill(color); } }
    /// Lays another picture over this one.
    pub fn put(&mut self, o: &Picture, x: usize, y: usize) {
        for r in 0..o.h { for c in 0..o.w {
            let to = &mut self.px[(y + r) * self.w + x + c];
            *to = over(o.px[r * o.w + c], *to);
        } }
    }
    fn rgba(&self) -> Vec<u8> { self.px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, (p >> 24) as u8]).collect() }
    pub fn save(&self, file: &str) -> Result<(), String> { save_animation(std::slice::from_ref(self), 1, file) }
}

fn over(a: u32, b: u32) -> u32 {
    let left = 255 - (a >> 24);
    [0, 8, 16, 24].into_iter().map(|s| ((a >> s & 255) + ((b >> s & 255) * left + 127) / 255).min(255) << s).sum()
}

/// One frame gives a plain PNG, more give an animated one.
pub fn save_animation(frames: &[Picture], fps: u16, file: &str) -> Result<(), String> {
    let go = || -> Result<(), Box<dyn std::error::Error>> {
        let mut e = png::Encoder::new(BufWriter::new(File::create(file)?), frames[0].w as u32, frames[0].h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        if frames.len() > 1 { e.set_animated(frames.len() as u32, 0)?; e.set_frame_delay(1, fps)?; }
        let mut w = e.write_header()?;
        for f in frames { w.write_image_data(&f.rgba())?; }
        Ok(w.finish()?)
    };
    go().map_err(|e| format!("{file}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clear_pixels_keep_the_background() { assert_eq!(over(0, 0xFF123456), 0xFF123456); }
    #[test]
    fn solid_pixels_replace_it() { assert_eq!(over(0xFFABCDEF, 0xFF123456), 0xFFABCDEF); }
    #[test]
    fn half_clear_pixels_mix() { assert_eq!(over(0x80800000, 0xFF0000FF), 0xFF80007F); }
}
