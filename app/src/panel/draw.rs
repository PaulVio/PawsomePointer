//! Puts the page on the screen. Draws the same whatever part of it is asked for.
use super::look::*;
use super::page::*;
use super::stage::{self, Card, Play, Small, Stage, MOVES};
use crate::settings::Pointer;
use crate::shortcut::Key;
use paw_core::motion::Act;
use crate::update::{Step, OWN};
use paw_ui::control::{rect, Rect};
use paw_ui::paint::{Canvas, Ink, Sprite};
use paw_ui::path::Path;
use paw_ui::text::{Words, BOLD, PLAIN, STRONG};

/// Pictures that are drawn once.
#[derive(Default)]
pub struct Art {
    /// One for each place in `Page::items`; none for a file with a mistake.
    pub small: Vec<Option<Small>>, pub cards: Vec<Card>, pub face: Sprite, pub sleeper: Sprite, pub pointers: [Sprite; 2],
}
pub struct Draw<'a> { pub page: &'a Page, pub look: &'a Look, pub words: &'a mut Words, pub art: &'a Art, pub stage: &'a Stage }

const WHITE: Ink = Ink(0xFFFF_FFFF);
const NIGHT: Ink = Ink(0xFF16_243B);
/// From points of a card to those of the window.
const CARD_SCALE: f32 = 108.0 / 94.0;
fn arrow(c: &mut Canvas, x: f32, y: f32, scale: f32, edge: Ink) {
    let p = Path::svg(ARROW).at(x, y, scale);
    c.fill(&p, WHITE);
    c.line(&p, 2.2 * scale, edge);
}

impl Draw<'_> {
    #[allow(clippy::too_many_arguments)]
    fn write(&mut self, c: &mut Canvas, text: &str, x: f32, y: f32, part: f32, size: f32, weight: i32, ink: Ink) { self.words.write(c, text, x, y, part, size, weight, ink); }
    /// What the hand is on stands out a little, and what is held down a little more.
    fn lit(&self, id: Id, ink: Ink) -> Ink { let p = self.page; if p.down == Some(id) { ink.mix(self.look.ink, 0.16) } else if p.over == Some(id) && p.down.is_none() { ink.mix(self.look.ink, 0.08) } else { ink } }
    fn pointed(&self, id: Id) -> bool { self.page.over == Some(id) && self.page.down.is_none_or(|d| d == id) }

    pub fn all(&mut self, c: &mut Canvas) {
        let words = &mut *self.words;
        let spots = self.page.spots(&mut |t, s, w| words.wide(t, s, w));
        if self.page.gear { self.gear(c, &spots); } else {
            if c.sees(STAGE) { self.stage(c); }
            if c.sees(LOW) { self.low(c, &spots); }
        }
        if c.sees(HEAD) { self.head(c, &spots); }
        if let Some(s) = self.page.focus.and_then(|f| spots.iter().find(|s| s.id == f)) {
            let at = match s.id { Id::Act(_) | Id::Point(_) | Id::Animal(_) => s.at, _ => s.at.grow(3.0) };
            let radius = (at.h / 2.0).min(19.0);
            c.ring(at, radius, 3.0, self.look.page);
            c.ring(at.grow(1.5), radius + 1.5, 2.5, self.look.on);
        }
        if let Some((id, text)) = self.page.tip() { if let Some(s) = spots.iter().find(|s| s.id == id) {
            let wide = self.words.wide(&text, 13.5, STRONG) + 20.0;
            let y = match id { Id::Act(_) | Id::Point(_) => s.at.y - 16.0, Id::Animal(_) => s.at.y - 24.0, Id::Bin => s.at.y - 28.0, _ => s.at.bottom() + 5.0 };
            let at = rect((s.at.middle().0 - wide / 2.0).clamp(8.0, SIZE.0 - wide - 8.0), y, wide, 24.0);
            c.round(at, 8.0, self.look.ink);
            self.write(c, &text, at.middle().0, at.middle().1, 0.5, 13.5, STRONG, self.look.page);
        } }
    }

    fn switch(&mut self, c: &mut Canvas, id: Id, at: Rect, on: bool) {
        let l = self.look;
        if on {
            c.round(at, 12.0, self.lit(id, l.on));
            c.fill(&Path::circle(at.x + 30.0, at.y + 12.0, 9.0), WHITE);
        } else {
            if self.pointed(id) { c.round(at, 12.0, l.edge.clear(0.2)); }
            c.ring(at, 12.0, 1.5, l.edge);
            c.fill(&Path::circle(at.x + 12.0, at.y + 12.0, 8.0), l.edge);
        }
    }
    fn dice(c: &mut Canvas, x: f32, y: f32, ink: Ink) {
        c.ring(rect(x + 0.5, y + 0.5, 19.0, 19.0), 6.0, 2.0, ink);
        for k in [6.5, 10.0, 13.5] { c.fill(&Path::circle(x + k, y + k, 1.7), ink); }
    }
    /// Words with a line under them.
    fn link(&mut self, c: &mut Canvas, id: Id, at: Rect, text: &str) {
        let ink = if self.pointed(id) { self.look.ink } else { self.look.soft };
        let y = at.middle().1;
        self.write(c, text, at.x, y, 0.0, 14.5, STRONG, ink);
        c.round(rect(at.x, y + 10.0, at.w, 1.3), 0.0, ink);
    }

    fn head(&mut self, c: &mut Canvas, spots: &[Spot]) {
        let (l, p) = (self.look, self.page);
        c.round(HEAD, 0.0, l.page);
        c.picture(&self.art.face, 45.5, 38.5);
        self.write(c, "PawsomePointer", 66.0, 26.0, 0.0, 15.0, STRONG, l.ink);
        for s in spots { match s.id {
            Id::Follow => self.switch(c, s.id, s.at, !p.paused),
            Id::Language => {
                if self.pointed(s.id) { c.round(s.at, 18.0, l.quiet); }
                c.line(&Path::svg(GLOBE).at(s.at.x + 12.0, s.at.y + 9.0, 1.0), 1.6, l.soft);
                self.write(c, p.say().other, s.at.x + 36.0, s.at.middle().1, 0.0, 14.5, STRONG, l.soft);
            }
            Id::Gear => {
                let (x, y) = s.at.middle();
                let (ground, ink) = if p.gear { (l.ink, l.page) } else { (self.lit(s.id, l.quiet), l.ink) };
                c.round(s.at, 20.0, ground);
                let k = 22.0 / 24.0;
                c.line(&Path::circle(x, y, 3.4 * k), 2.0 * k, ink);
                c.line(&Path::circle(x, y, 7.2 * k), 2.0 * k, ink);
                for n in 0..8 {
                    let (sin, cos) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                    c.fill(&Path::svg("M-1.8 -7.4 H1.8 V-10.6 H-1.8 Z").turned(sin.atan2(cos)).at(x, y, k), ink);
                }
            }
            Id::Small | Id::Close => {
                let close = s.id == Id::Close;
                if self.pointed(s.id) { c.round(s.at, 0.0, if close { Ink(0xFFC4_2B1C) } else { l.quiet }); }
                let ink = if close && self.pointed(s.id) { WHITE } else { l.ink };
                let (x, y) = s.at.middle();
                c.line(&Path::svg(if close { "M-5 -5 L5 5 M5 -5 L-5 5" } else { "M-5 0 H5" }).at(x, y, 1.0), 1.3, ink);
            }
            _ => {}
        } }
    }

    fn stage(&mut self, c: &mut Canvas) {
        let (l, p) = (self.look, self.page);
        const LINE: f32 = 346.0;
        c.round(rect(0.0, 52.0, 1000.0, 300.0), 0.0, l.wall);
        let arch = Path::svg("M368 346 V208 A132 132 0 0 1 632 208 V346 Z");
        c.line(&arch, 7.0, l.frame);
        c.fill(&arch, l.glass);
        if l.dark {
            c.fill(&Path::circle(424.0, 164.0, 19.0), l.sun);
            c.fill(&Path::circle(415.0, 158.0, 17.0), l.glass);
            for (x, y) in [(586.0, 164.0), (550.0, 122.0), (604.0, 230.0), (490.0, 106.0), (396.0, 238.0), (386.0, 292.0)] { c.fill(&Path::circle(x, y, 2.0), WHITE.clear(0.8)); }
        } else { c.fill(&Path::circle(424.0, 164.0, 20.0), l.sun); }
        c.round(rect(0.0, LINE, 1000.0, 118.0), 0.0, l.floor);
        c.round(rect(0.0, LINE, 1000.0, 4.0), 0.0, l.floor2);
        c.fill(&Path::ellipse(500.0, 385.0, 164.0, 25.0), l.rug);
        let (x, y) = self.stage.stands();
        c.picture(&self.stage.sprite, x, y);
        if let Some((x, y)) = self.stage.pointer() { arrow(c, x, y, 1.15, NIGHT); }
        for k in 0..8 { self.act(c, k); }
        self.sliders(c);
        let words = &mut *self.words;
        for (piece, at) in p.bar(&mut |t, s, w| words.wide(t, s, w)) { self.piece(c, piece, at); }
    }

    /// A picture of a move, with a few lines around it that say what the mouse does.
    fn act(&mut self, c: &mut Canvas, k: usize) {
        let (l, id) = (self.look, Id::Act(k));
        let at = rect(32.0 + 116.0 * (k % 2) as f32, 76.0 + 92.0 * (k / 2) as f32, 108.0, 84.0);
        if !c.sees(at) { return; }
        let plays = self.stage.play == Play::Move(k);
        c.round(at, 16.0, if plays { l.pick } else if self.pointed(id) { l.lit } else { l.veil });
        if plays { c.ring(at, 16.0, 2.0, l.ink); }
        let Some(d) = self.art.cards.get(k) else { return };
        let (ox, oy, z) = (at.x - CARD_SCALE, at.y + 6.5 * CARD_SCALE, CARD_SCALE);
        let to = |x: f32, y: f32| (ox + x * z, oy + y * z);
        let line = |c: &mut Canvas, d: &str| c.line(&Path::svg(d).at(ox, oy, z), 2.4 * z, l.mark);
        let (x, y) = to(d.foot.0, d.foot.1);
        c.picture(&d.sprite, x, y);
        let (x0, right) = (d.at.x.max(20.0), d.at.right());
        match MOVES[k].act {
            Act::Walk => line(c, &format!("M{} 46 h-5 M{} 53 h-5", x0 - 4.0, x0 - 7.0)),
            Act::Run => line(c, &format!("M{} 29 h-9 M{} 37 h-14 M{} 45 h-9", x0 - 4.0, x0 - 2.0, x0 - 4.0)),
            Act::TapLeft => {
                let (x, y) = ((right + 1.0).min(76.0), 36.0);
                for (ink, wide) in [(l.tile, 5.0), (l.mark, 2.5)] { c.line(&Path::svg(&format!("M{} {} l-1 -6 M{} {} l4 -5 M{} {} l6 -1", x - 1.0, y - 7.0, x + 6.0, y - 5.0, x + 11.0, y + 1.0)).at(ox, oy, z), wide * z, ink); }
                let (x, y) = to(x, y);
                arrow(c, x, y, 0.92 * z, NIGHT);
            }
            Act::Hold => {
                line(c, &format!("M{} 50 q-3 -17 8 -31 M{} 42 q-1 -10 5 -19", x0 - 9.0, x0 - 16.0).replace("M4 ", "M5 "));
                let (x, y) = to((d.tip.0 + 2.0).min(78.0), d.tip.1.clamp(2.0, 37.0));
                arrow(c, x, y, 0.92 * z, NIGHT);
            }
            Act::Roll => { line(c, "M76 50 a30 30 0 0 0 3 -33 m-7 2.5 l6.6 -3.6 l3.6 6.6"); line(c, "M20 12 a30 30 0 0 0 -3 33 m7 -2.5 l-6.6 3.6 l-3.6 -6.6"); }
            Act::Purr => for (x, y, s) in [(13.0, 8.0, 1.0), (84.0, 14.0, 0.8)] { let (x, y) = to(x, y); c.fill(&Path::svg(HEART).at(x, y, s * z), Ink(0xFFE0_566B)); },
            Act::Dizzy => {
                let y = (d.at.y - 1.0).max(3.0);
                for (ink, wide) in [(l.tile, 5.0), (l.mark, 2.2)] { c.line(&Path::ellipse(48.0, y, 24.0, 7.0).at(ox, oy, z), wide * z, ink); }
                for (x, y) in [(27.0, y + 3.0), (50.0, y + 5.5), (70.0, y - 2.0)] { let (x, y) = to(x, y); let s = Path::svg(STAR).at(x, y, 7.0 * z); c.line(&s, 2.5 * z, l.tile); c.fill(&s, Ink(0xFFE8_A51C)); }
            }
            _ => for (x, y, size) in [(76.0, 17.0, 15.0), (85.0, 9.0, 11.0)] { let (x, y) = to(x, y); self.write(c, "z", x, y, 0.5, size * z, BOLD, l.ink); },
        }
    }

    fn sliders(&mut self, c: &mut Canvas) {
        if !c.sees(CARD.grow(40.0)) { return; }
        let (l, p) = (self.look, self.page);
        // Against white a white animal that is hardly there would not be seen at all.
        c.round(CARD, 20.0, if p.down == Some(Id::Slide(1)) { l.tile.mix(l.wall, 0.6) } else { l.tile });
        for (k, name) in [p.say().size, p.say().opacity, p.say().speed].into_iter().enumerate() {
            let (at, track) = (Page::line(k), Page::track(k));
            let (x, y) = (track.at(p.value(k)), at.y + 4.0);
            self.write(c, name, at.x, at.y - 21.0, 0.0, 15.0, STRONG, l.ink);
            c.round(at, 4.0, l.track);
            c.round(rect(at.x, at.y, x - at.x, 8.0), 4.0, l.ink);
            c.fill(&Path::circle(track.at(track.usual), y, 2.5), l.tile);
            if p.down == Some(Id::Slide(k)) { c.fill(&Path::circle(x, y, 16.0), l.pick); } else if self.pointed(Id::Slide(k)) { c.fill(&Path::circle(x, y, 14.0), l.quiet); }
            c.fill(&Path::circle(x, y, 10.0), l.ink);
            c.fill(&Path::circle(x, y, 6.5), l.knob);
        }
        if let Some((_, text)) = p.reading() {
            let wide = self.words.wide(&text, 14.5, STRONG) + 24.0;
            let at = rect(CARD.middle().0 - wide / 2.0, 406.0, wide, 26.0);
            c.round(at, 9.0, l.ink);
            self.write(c, &text, at.middle().0, at.middle().1, 0.5, 14.5, STRONG, l.page);
        }
    }

    fn piece(&mut self, c: &mut Canvas, piece: Piece, at: Rect) {
        let l = self.look;
        let (x, y) = at.middle();
        match piece {
            Piece::Name(n) => { let n = self.words.fit(&n, at.w + 1.0, 21.0, BOLD); self.write(c, &n, x, y, 0.5, 21.0, BOLD, l.ink); }
            Piece::Note(t) => self.write(c, t, x, y, 0.5, 15.0, STRONG, l.ink),
            Piece::Done(t) => { c.line(&Path::svg(CHECK).at(at.x, y - 8.0, 1.0), 2.4, l.good); self.write(c, t, at.x + 20.0, y, 0.0, 14.5, STRONG, l.good); }
            Piece::Button(id, t) => {
                let strong = strong(id);
                c.round(at, 18.0, self.lit(id, if strong { l.on } else { l.tile }));
                let ink = if strong { l.ont } else { l.ink };
                if id == Id::Again { Self::dice(c, at.x + 15.0, y - 10.0, ink); self.write(c, t, at.x + 42.0, y, 0.0, 15.0, STRONG, ink); } else { self.write(c, t, x, y, 0.5, 15.0, if strong { BOLD } else { STRONG }, ink); }
            }
            Piece::Bin => { c.round(at, 18.0, if self.pointed(Id::Bin) { l.lit } else { l.veil }); c.line(&Path::svg(BIN).at(x - 8.0, y - 8.0, 1.0), 1.9, l.ink); }
        }
    }

    fn low(&mut self, c: &mut Canvas, spots: &[Spot]) {
        let (l, p) = (self.look, self.page);
        c.round(LOW, 0.0, l.low);
        let busy = p.pieces().iter().any(|p| matches!(p, Piece::Button(id, _) if strong(*id)));
        for s in spots { match s.id {
            Id::Tab(k) => {
                let now = k == p.tab;
                if now { c.round(s.at, 17.0, l.ink); } else if self.pointed(s.id) { c.round(s.at, 17.0, l.soft.clear(0.16)); }
                let (x, y) = s.at.middle();
                self.write(c, p.say().kinds[k], x, y, 0.5, 15.0, STRONG, if now { l.page } else { l.soft });
            }
            Id::Roll => {
                let (ground, ink) = if busy { (l.tile.mix(l.quiet, l.dark as u8 as f32), l.ink) } else { (l.on, l.ont) };
                c.round(s.at, 18.0, self.lit(s.id, ground));
                Self::dice(c, s.at.x + 14.0, s.at.y + 8.0, ink);
                self.write(c, p.say().roll, s.at.x + 42.0, s.at.middle().1, 0.0, 15.0, BOLD, ink);
            }
            Id::Add => {
                let calm = p.nobody();
                if calm || self.pointed(s.id) { c.round(s.at, 18.0, self.lit(s.id, if l.dark { l.quiet } else { l.tile })); }
                c.line(&Path::svg(PLUS).at(s.at.x + 12.0, s.at.y + 9.0, 1.0), 2.4, l.ink);
                self.write(c, p.say().add, s.at.x + 38.0, s.at.middle().1, 0.0, 15.0, STRONG, l.ink);
            }
            Id::How => self.link(c, s.id, s.at, p.say().how),
            _ => {}
        } }
        if p.nobody() { if let Some(r) = spots.iter().find(|s| s.id == Id::Roll) { self.write(c, p.say().nobody, r.at.x - 22.0, r.at.middle().1, 1.0, 15.0, STRONG, l.ink); } }
        self.plank(c, 626.0);
        if !p.row.is_empty() { self.row(c); }
        if let Some((from, long)) = p.scroll.thumb() {
            let thick = if self.pointed(Id::Bar) || p.down == Some(Id::Bar) { 8.0 } else { 4.0 };
            c.round(rect(SHELF.x, 656.0 - thick / 2.0, SHELF.w, thick), thick / 2.0, l.groove);
            c.round(rect(SHELF.x + from, 656.0 - thick / 2.0, long, thick), thick / 2.0, l.thumb);
        }
    }
    fn plank(&mut self, c: &mut Canvas, y: f32) {
        c.round(rect(32.0, y, 936.0, 16.0), 6.0, self.look.board2);
        c.within(rect(32.0, y, 936.0, 11.0), |c| c.round(rect(32.0, y, 936.0, 16.0), 6.0, self.look.board));
    }
    fn row(&mut self, c: &mut Canvas) {
        let (l, p, art) = (self.look, self.page, self.art);
        let foot = SHELF.bottom();
        c.within(rect(SHELF.x, SHELF.y - 12.0, SHELF.w, SHELF.h + 12.0), |c| {
            for (k, place) in p.row.iter().enumerate() {
                let (x, wide) = (SHELF.x + place.x - PAD - p.scroll.at, place.wide + 2.0 * PAD);
                if x > SHELF.right() || x + wide < SHELF.x { continue; }
                let arch = |end: &str| { let r = wide / 2.0; Path::svg(&format!("M{} {foot} V{} a{} {} 0 0 1 {} 0 V{foot}{end}", x + 1.3, foot - 100.0 + r + 1.0, r - 1.3, r - 1.3, wide - 2.6)) };
                let chosen = matches!(&p.items[place.item], paw_core::shelf::Item::Good { id, .. } if *id == p.settings.character);
                if chosen && p.rolled() { c.line(&arch("").dashed(6.0, 5.0), 2.2, l.edge); }
                else if chosen { let a = arch(" Z"); c.fill(&a, l.pick); c.line(&a, 2.5, l.ink); }
                else if self.pointed(Id::Animal(k)) { c.fill(&arch(" Z"), l.pick.clear(0.5)); }
                match art.small.get(place.item) {
                    Some(Some(s)) => c.picture(&s.sprite, x + PAD - s.left, foot - 7.0 - s.low),
                    _ => { c.line(&arch("").dashed(6.0, 5.0), 2.2, l.edge); self.words.write(c, "!", x + wide / 2.0, foot - 42.0, 0.5, 30.0, BOLD, l.mark); }
                }
            }
            if p.scroll.at > 0.5 { c.fade(rect(SHELF.x, SHELF.y - 12.0, 14.0, 112.0), l.low, false); }
            if p.scroll.at < p.scroll.most() - 0.5 { c.fade(rect(SHELF.right() - 14.0, SHELF.y - 12.0, 14.0, 112.0), l.low, true); }
        });
    }

    fn gear(&mut self, c: &mut Canvas, spots: &[Spot]) {
        let (l, p, s) = (self.look, self.page, self.page.say());
        c.round(rect(0.0, 52.0, 1000.0, 620.0), 0.0, l.quiet);
        self.write(c, s.gear, 84.0, 88.0, 0.0, 22.0, BOLD, l.ink);
        for (x, names) in [(32.0, [s.pointer, s.start, s.key]), (512.0, s.hide)] {
            c.round(rect(x, 128.0, 456.0, 304.0), 20.0, l.page);
            for (k, name) in names.into_iter().enumerate() {
                let y = 184.0 + 96.0 * k as f32;
                if k > 0 { c.round(rect(x + 24.0, y - 48.0, 408.0, 1.0), 0.0, l.line); }
                self.write(c, name, x + 24.0, y, 0.0, 15.0, STRONG, l.ink);
            }
        }
        self.plank(c, 590.0);
        c.picture(&self.art.sleeper, 500.0, 596.0);
        let words = &mut *self.words;
        let (x, at) = p.update_at(&mut |t, s, w| words.wide(t, s, w));
        self.write(c, OWN, x, at.middle().1, 0.0, 14.5, PLAIN, l.soft);
        if !spots.iter().any(|s| s.id == Id::Update) { self.write(c, &p.update(), at.x, at.middle().1, 0.0, 14.5, STRONG, if p.step == Step::Newest { l.good } else { l.ink }); }
        for spot in spots { let (id, at) = (spot.id, spot.at); let (x, y) = at.middle(); match id {
            Id::Back => { c.round(at, 20.0, self.lit(id, l.page)); c.line(&Path::svg(BACK).at(x - 10.0, y - 10.0, 1.0), 2.6, l.ink); }
            Id::Point(k) => {
                let now = k == match p.settings.pointer { Pointer::Arrow => 0, Pointer::Dot => 1, Pointer::Paw => 2 };
                c.round(at, 14.0, if now { l.pick } else { self.lit(id, l.quiet) });
                if now { c.ring(at, 14.0, 2.0, l.ink); }
                if k == 0 { arrow(c, x - 8.5, y - 14.0, 1.35, NIGHT); } else { c.picture(&self.art.pointers[k - 1], x, y); }
            }
            Id::Start => self.switch(c, id, at, p.starts),
            Id::KeyOn => self.switch(c, id, at, p.settings.menu_key != Key::Off),
            Id::KeyPick => {
                let mut right = at.x - 4.0;
                for name in ["Shift", "Alt", "Ctrl"] {
                    let wide = self.words.wide(name, 13.0, STRONG) + 16.0;
                    c.round(rect(right - wide, at.y, wide, at.h), 8.0, l.quiet);
                    self.write(c, name, right - wide / 2.0, y, 0.5, 13.0, STRONG, l.ink);
                    right -= wide + 4.0;
                }
                if self.pointed(id) { c.round(at, 8.0, l.quiet); }
                c.ring(at, 8.0, 1.5, l.edge);
                self.write(c, p.settings.menu_key.name().rsplit('+').next().unwrap_or(""), at.x + 9.0, y, 0.0, 13.0, STRONG, l.ink);
                c.line(&Path::svg(DOWN).at(at.x + 23.0, y - 6.0, 1.0), 2.2, l.ink);
            }
            Id::Hide(k) => self.switch(c, id, at, [p.settings.fade_when_typing, p.settings.hide_on_full_screen, p.settings.hide_from_screenshots][k]),
            Id::Guide => self.link(c, id, at, s.guide),
            Id::Update => if matches!(p.step, Step::Found(_)) { c.round(at, 18.0, self.lit(id, l.pick)); self.write(c, &p.update(), x, y, 0.5, 15.0, BOLD, l.ink); } else { self.link(c, id, at, &p.update()); }
            Id::Reset => self.link(c, id, at, s.reset),
            Id::Quit => { c.round(at, 18.0, self.lit(id, l.page)); self.write(c, s.quit, x, y, 0.5, 15.0, STRONG, l.ink); }
            _ => {}
        } }
    }
}

/// A pointer as the program shows it, as a picture with its middle as the foot.
pub fn pointer((px, _): (Vec<u32>, (u32, u32)), size: usize) -> Sprite { Sprite { px, w: size, h: size, foot: (size as i32 / 2, size as i32 / 2) } }
pub fn cards(c: &paw_core::pack::Character, zoom: f32) -> Vec<Card> { (0..MOVES.len()).map(|k| stage::card(c, k, zoom * CARD_SCALE)).collect() }
