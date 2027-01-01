//! Words, drawn by Windows itself: it puts the vowels and tones of Thai where they belong.
use crate::paint::{Canvas, Ink};
use std::{collections::HashMap, ptr::{null, null_mut}, rc::Rc};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::SIZE;
use windows_sys::Win32::Graphics::Gdi::*;

pub const PLAIN: i32 = 400;
pub const STRONG: i32 = 600;
pub const BOLD: i32 = 700;

/// `left`: pixels in front of where the word starts. `wide`: how far the next word is.
struct Word { cover: Vec<[u8; 3]>, w: usize, left: i32, rise: i32, wide: i32 }

pub struct Words { dc: HDC, zoom: f32, fonts: HashMap<(i32, i32, bool), HFONT>, seen: HashMap<(String, i32, i32), Rc<Word>> }

fn is_thai(text: &str) -> bool { text.chars().any(|c| ('\u{e00}'..='\u{e7f}').contains(&c)) }
/// Cut where Thai letters begin or end, because each of the two fonts looks heavier in the letters of the other. A space stays with what is before it.
fn runs(text: &str) -> Vec<&str> {
    let (mut out, mut from, mut thai) = (vec![], 0, None);
    for (i, c) in text.char_indices().filter(|(_, c)| *c != ' ') {
        let now = ('\u{e00}'..='\u{e7f}').contains(&c);
        if thai.is_some_and(|t| t != now) { out.push(&text[from..i]); from = i; }
        thai = Some(now);
    }
    out.push(&text[from..]);
    out
}

impl Words {
    pub fn new(zoom: f32) -> Words {
        // SAFETY: a drawing board in memory, freed in `drop`.
        let dc = unsafe { CreateCompatibleDC(null_mut()) };
        unsafe { SetTextColor(dc, 0xFF_FFFF); SetBkMode(dc, TRANSPARENT as i32); SetTextAlign(dc, TA_BASELINE | TA_LEFT); }
        Words { dc, zoom, fonts: HashMap::new(), seen: HashMap::new() }
    }

    fn word(&mut self, text: &str, size: f32, weight: i32) -> Rc<Word> {
        let high = (size * self.zoom).round().max(1.0) as i32;
        let key = (text.to_string(), high, weight);
        if let Some(w) = self.seen.get(&key) { return w.clone(); }
        let thai = is_thai(text);
        // Both are of one family, and the second has the Thai letters.
        let font = *self.fonts.entry((high, weight, thai)).or_insert_with(|| {
            let (face, weight) = if thai { (w!("Leelawadee UI"), if weight >= STRONG { BOLD } else { PLAIN }) } else if weight == STRONG { (w!("Segoe UI Semibold"), STRONG) } else { (w!("Segoe UI"), weight) };
            // SAFETY: the name ends in zero.
            unsafe { CreateFontW(-high, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_TT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32, CLEARTYPE_NATURAL_QUALITY, FF_SWISS as u32, face) }
        });
        let letters: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: lengths go along with their pointers, and the picture has w * h pixels and is freed again.
        let word = unsafe {
            SelectObject(self.dc, font);
            let (mut wide, mut metric): (SIZE, TEXTMETRICW) = (std::mem::zeroed(), std::mem::zeroed());
            GetTextExtentPoint32W(self.dc, letters.as_ptr(), letters.len() as i32, &mut wide);
            GetTextMetricsW(self.dc, &mut metric);
            // Marks may stand out on every side.
            let (left, more) = (high / 2 + 2, high / 2 + 2);
            let (w, h, rise) = (wide.cx + 2 * left, metric.tmHeight + 2 * more, metric.tmAscent + more);
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB, ..std::mem::zeroed() };
            let mut bits = null_mut();
            let picture = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let mut cover = vec![];
            if !picture.is_null() && !bits.is_null() {
                let before = SelectObject(self.dc, picture);
                ExtTextOutW(self.dc, left, rise, 0, null(), letters.as_ptr(), letters.len() as u32, null());
                GdiFlush();
                cover = std::slice::from_raw_parts(bits.cast::<[u8; 4]>(), (w * h) as usize).iter().map(|p| [p[2], p[1], p[0]]).collect();
                SelectObject(self.dc, before);
                DeleteObject(picture);
            }
            Word { cover, w: w as usize, left, rise, wide: wide.cx }
        };
        let word = Rc::new(word);
        self.seen.insert(key, word.clone());
        word
    }

    /// How wide it is, in points.
    pub fn wide(&mut self, text: &str, size: f32, weight: i32) -> f32 { runs(text).into_iter().map(|t| self.word(t, size, weight).wide).sum::<i32>() as f32 / self.zoom }

    /// Writes it from `x` on, its capital letters centred on `y`. `part`: how much of its width lies to the left of `x`, so 0.5 centres it.
    #[allow(clippy::too_many_arguments)]
    pub fn write(&mut self, c: &mut Canvas, text: &str, x: f32, y: f32, part: f32, size: f32, weight: i32, ink: Ink) {
        let words: Vec<_> = runs(text).into_iter().map(|t| self.word(t, size, weight)).collect();
        let wide: i32 = words.iter().map(|w| w.wide).sum();
        let (mut x, y) = ((x * self.zoom - wide as f32 * part).round() as i32, ((y + size * 0.355) * self.zoom).round() as i32);
        for w in words { if w.w > 0 { c.cover(x - w.left, y - w.rise, w.w, &w.cover, ink); } x += w.wide; }
    }

    /// As much of it as fits into `room`, with an ellipsis if something is missing.
    pub fn fit(&mut self, text: &str, room: f32, size: f32, weight: i32) -> String {
        if self.wide(text, size, weight) <= room { return text.into(); }
        let all: Vec<char> = text.chars().collect();
        (1..all.len()).rev().map(|n| format!("{}…", all[..n].iter().collect::<String>().trim_end())).find(|t| self.wide(t, size, weight) <= room).unwrap_or_else(|| "…".into())
    }
}
impl Drop for Words { fn drop(&mut self) { unsafe { DeleteDC(self.dc); for f in self.fonts.values() { DeleteObject(*f); } } } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_text_is_cut_where_the_letters_change() {
        assert_eq!(runs("เปิดพร้อม Windows"), ["เปิดพร้อม ", "Windows"]);
        assert_eq!(runs("ขนาด 200%"), ["ขนาด ", "200%"]);
        for whole in ["Take a break", "ปิดได้เลย เปิดใหม่", "", " "] { assert_eq!(runs(whole), [whole]); }
        assert_eq!(runs("a ก b").concat(), "a ก b");
    }
    use crate::control::rect;
    /// The box of everything light, in points.
    fn written(zoom: f32, text: &str, part: f32) -> (f32, f32, f32, f32) {
        let (w, h) = ((300.0 * zoom) as usize, (60.0 * zoom) as usize);
        let mut px = vec![0xFF00_0000u32; w * h];
        Words::new(zoom).write(&mut Canvas::new(&mut px, w, h, zoom, rect(0.0, 0.0, 300.0, 60.0)), text, 150.0, 30.0, part, 20.0, STRONG, Ink(0xFFFF_FFFF));
        let on: Vec<(f32, f32)> = (0..w * h).filter(|&i| px[i] >> 8 & 255 > 90).map(|i| ((i % w) as f32 / zoom, (i / w) as f32 / zoom)).collect();
        assert!(!on.is_empty(), "nothing was written");
        on.iter().fold((999.0, 999.0, 0.0, 0.0), |a: (f32, f32, f32, f32), p| (a.0.min(p.0), a.1.min(p.1), a.2.max(p.0), a.3.max(p.1)))
    }
    #[test]
    fn words_are_centred_at_every_zoom() {
        for z in [1.0, 1.5, 2.0] {
            let (x0, y0, x1, y1) = written(z, "HEH", 0.5);
            assert!(((x0 + x1) / 2.0 - 150.0).abs() < 1.6 && ((y0 + y1) / 2.0 - 30.0).abs() < 1.2, "{z}: {x0} {y0} {x1} {y1}");
        }
    }
    #[test]
    fn a_tone_stands_above_its_vowel_and_takes_no_room() {
        let mut w = Words::new(1.0);
        assert!((w.wide("ปุ่ม", 20.0, STRONG) - w.wide("ปม", 20.0, STRONG)).abs() < 1.5);
        let [plain, vowel, tone] = ["นม", "นี", "นี่"].map(|t| written(1.0, t, 0.0).1);
        assert!(vowel < plain - 1.0 && tone < vowel - 1.0, "{plain} {vowel} {tone}");
    }
    #[test]
    fn what_does_not_fit_is_cut_with_an_ellipsis() {
        let mut w = Words::new(1.0);
        assert_eq!(w.fit("Som", 100.0, 20.0, BOLD), "Som");
        let cut = w.fit("A very long name for a small animal", 120.0, 20.0, BOLD);
        assert!(cut.ends_with('…') && w.wide(&cut, 20.0, BOLD) <= 120.0 && cut.len() > 8, "{cut}");
    }
}
