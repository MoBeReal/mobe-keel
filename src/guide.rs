//! The "How to play" page: the rules on a pale sky, a loaded ship on the waves, and under
//! them what happens when nobody watches the lean. It scrolls, and looks like the web
//! version. The layout comes from MoBe Capsize.

use crate::art::art;
use crate::picture::{draw_crate_at, draw_scale, draw_small_ship, on_scale};
use crate::settings::Paint;
use crate::touch;
use crate::ui::*;
use macroquad::prelude::*;
use mobe_keel::engine::{extent, Cells, Good, Shape, H, W};
use std::f32::consts::PI;

const SKY: Color = rgb(0x8fd3ee);
const SKY_LOW: Color = rgb(0xe9f8f0);
const DEEP: Color = rgb(0x084455);
const TRACK: Color = Color { r: 0.055, g: 0.373, b: 0.460, a: 1.0 };
const FOAM: Color = rgb(0xf3fbfc);
const THUMB: Color = Color { r: 0.300, g: 0.580, b: 0.670, a: 1.0 };

/// The rules. Words between ** are bold.
const RULES: [&str; 9] = [
    "Turn each crate, choose its place and let it down into the hold. For the seven shapes of four squares that you may know from other games, choose **Classic** crates in the menu.",
    "Fill a row from side to side and it is stowed away below. Several rows at once are worth much more.",
    "**The ship leans towards her heavier side.** Weight near the hull tips her more than weight in the middle.",
    "The white needle shows the lean now. The dashed marker shows the lean if you let the crate go where it is. The ship's cat minds the lean too.",
    "If the needle is in the green middle once a row is stowed, the row counts double.",
    "**Calm harbour:** if she leans into the striped red, you have two crates to put her right. A very bad lean tips her at once.",
    "**Storm sea:** waves rock her, crates come faster, and she can stand the red for only three seconds.",
    "Bad crate? Throw it overboard. You start with three throws and earn another every six rows, up to five.",
    "The game also ends when the hold is too full for the next crate.",
];

const CONTROLS: [&str; 3] = [
    "**Keyboard:** Left and Right move the crate, Up or X turns it, Z turns it back, Down lowers it, Space lets it go and C throws it overboard. A, D, W and S work like the arrows. **P** or **Esc** pauses, **M** switches the music, **F11** fills the screen, **F12** saves a picture of the ship and **F1** opens this page.",
    "**Controller:** the stick or direction pad moves and lowers the crate. The bottom button (A) turns it, the right one (B) turns it back, the left one (X) throws it overboard, and the top one (Y) or Up on the direction pad lets it go. The shoulder buttons turn it too, and Start pauses.",
    "Too much movement on the screen? Turn **Motion** off with the wave button at the top. The ship stays upright and the water still, and the needle goes on showing the lean.",
];

/// The same for a touch screen.
const TOUCH_CONTROLS: [&str; 3] = [
    "**Drag** the crate left or right, and it goes as far as your finger. Drag down to lower it. **Swipe down** to let it go. **Tap** to turn it: right of the ship's middle turns it to the right, left of it to the left.",
    "The **buttons** do the same, and **Turn** always turns to the right. If you don't need them, turn them off in the settings, and the ship gets larger. The button beside the next crates throws a crate overboard.",
    "Too much movement on the screen? Turn **Motion** off in the settings. The ship stays upright and the water still, and the needle goes on showing the lean. If the game is slow on your phone, choose **Light** graphics there.",
];

fn controls() -> &'static [&'static str; 3] {
    if touch::on() {
        &TOUCH_CONTROLS
    } else {
        &CONTROLS
    }
}

const STORY: [&str; 2] = [
    "Two simulated players loaded 200 calm ships each. Both packed equally carefully, but only one looked at the lean.",
    "Each game stopped at 400 crates. The players are programs and place crates without hurry, so they say little about how hard the game feels to a person.",
];

/// Ships capsized, out of 200. (tests/prototype.rs checks these.)
const CAPSIZED: [(&str, u32); 2] = [("Ignored the lean", 62), ("Watched the lean", 0)];

#[derive(Clone, Copy)]
enum Face {
    Title,
    Text,
    Bold,
}

/// Text of one size and colour.
#[derive(Clone, Copy)]
struct Ink {
    face: Face,
    size: f32,
    line: f32, // line height, as a multiple of the size
    color: Color,
}

pub struct Guide {
    /// The ship's colour.
    pub paint: Paint,
    title: Font,
    text: Font,
    bold: Font,
    scroll: f32,
    target: f32,
    thumb_grab: Option<f32>, // dragging the scroll bar: where on it the mouse took hold
    /// A finger dragging the page: where it was, and how fast it goes.
    finger: Option<(f32, f32)>,
}

impl Guide {
    pub fn new(title: Font) -> Guide {
        let font = |bytes: &[u8]| load_ttf_font_from_bytes(bytes).expect("the bundled fonts should load");
        Guide {
            paint: Paint::Red,
            title,
            text: font(include_bytes!("../assets/NunitoSans-Regular.ttf")),
            bold: font(include_bytes!("../assets/NunitoSans-ExtraBold.ttf")),
            scroll: 0.0,
            target: 0.0,
            thumb_grab: None,
            finger: None,
        }
    }

    /// Back to the top, for when the page is opened.
    pub fn open(&mut self) {
        (self.scroll, self.target, self.thumb_grab, self.finger) = (0.0, 0.0, None, None);
    }

    // ----- Input ---------------------------------------------------------------

    /// Scroll the page. Returns true when the player asks to go back to the game.
    pub fn update(&mut self, b: &Ui, m: Vec2, pad: f32) -> bool {
        let view = screen_height() - b.header_h;
        let most = (self.page(b, false, 0.0) - view).max(0.0);
        // Windows reports the wheel in steps of 120, other systems in steps of 1.
        let wheel = mouse_wheel().1 / if cfg!(windows) { 120.0 } else { 1.0 };
        self.target -= wheel * 110.0 * b.u;
        let held = |key: KeyCode| is_key_down(key) as u8 as f32;
        self.target += (held(KeyCode::Down) - held(KeyCode::Up) + pad) * 900.0 * b.u * get_frame_time();
        let pages = |key: KeyCode| is_key_pressed(key) as u8 as f32;
        let turn = pages(KeyCode::PageDown) + pages(KeyCode::Space) - pages(KeyCode::PageUp);
        self.target += turn * view * 0.85;
        if is_key_pressed(KeyCode::Home) {
            self.target = 0.0;
        }
        if is_key_pressed(KeyCode::End) {
            self.target = most;
        }
        // The scroll bar: drag it, or click beside it to jump there.
        let (lane, thumb) = self.scroll_bar(b, most);
        let mut back = false;
        if is_mouse_button_pressed(MouseButton::Left) {
            if m.y > b.header_h && self.back_button(b).contains(m) {
                back = true;
            } else if touch::on() {
                self.finger = Some((m.y, 0.0));
            } else if most > 0.0 && lane.contains(m) {
                self.thumb_grab = Some(if thumb.contains(m) { m.y - thumb.y } else { thumb.h / 2.0 });
            }
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.thumb_grab = None;
        }
        if let Some((y, speed)) = self.finger {
            if is_mouse_button_down(MouseButton::Left) {
                // The page stays under the finger.
                self.target -= m.y - y;
                self.scroll = self.target;
                let now = (m.y - y) / get_frame_time().max(1e-3);
                self.finger = Some((m.y, mix(speed, now, 0.35)));
            } else {
                // Let go: it runs on a little.
                self.target -= speed * 0.25;
                self.finger = None;
            }
        }
        if let Some(grab) = self.thumb_grab {
            let room = (lane.h - thumb.h).max(1.0);
            self.target = (m.y - grab - lane.y) / room * most;
            self.scroll = self.target;
        }
        self.target = self.target.clamp(0.0, most);
        let quick = if touch::on() { 7.0 } else { 14.0 };
        self.scroll += (self.target - self.scroll) * (get_frame_time() * quick).min(1.0);
        self.scroll = self.scroll.clamp(0.0, most);
        back
    }

    /// The strip the scroll bar runs in, and the bar.
    fn scroll_bar(&self, b: &Ui, most: f32) -> (Area, Area) {
        let view = screen_height() - b.header_h;
        let lane = Area { x: screen_width() - 16.0 * b.u, y: b.header_h, w: 16.0 * b.u, h: view };
        let h = (view * view / (view + most)).max(40.0 * b.u);
        let y = lane.y + (view - h) * if most > 0.0 { self.scroll / most } else { 0.0 };
        (lane, Area { x: lane.x + 4.0 * b.u, y, w: 8.0 * b.u, h })
    }

    /// The button back to the game, at the top of the page.
    fn back_button(&self, b: &Ui) -> Area {
        let (x, w) = content(b);
        let u = b.u;
        // On a phone the title needs the room.
        let width = if w < 420.0 * u { 84.0 } else { 172.0 } * u;
        Area { x: x + w - width, y: b.header_h - self.scroll + 22.0 * u, w: width, h: 44.0 * u }
    }

    // ----- Drawing ---------------------------------------------------------------

    pub fn draw(&self, b: &Ui, m: Vec2, time: f32) {
        let height = self.page(b, true, time);
        let u = b.u;
        let back = self.back_button(b);
        key(&back, 10.0 * u, u, if back.contains(m) { CORAL_HOVER } else { CORAL });
        let ink = Ink { face: Face::Bold, size: 16.0 * u, line: 1.0, color: CORAL_INK };
        let word = if back.w < 100.0 * u { "Back" } else { "Back to the game" };
        let w = self.width(word, ink);
        self.plain(word, back.x + (back.w - w) / 2.0, back.y + back.h / 2.0 + ink.size * 0.35, ink);
        let most = height - (screen_height() - b.header_h);
        if most > 0.0 {
            let (_, thumb) = self.scroll_bar(b, most);
            rounded_rect(thumb.x, thumb.y, thumb.w, thumb.h, thumb.w / 2.0, with_alpha(THUMB, 0.9));
        }
    }

    /// Lay the page out, and draw it if `show`. Returns its height.
    fn page(&self, b: &Ui, show: bool, time: f32) -> f32 {
        let u = b.u;
        let (x, w) = content(b);
        let sw = screen_width();
        let top = b.header_h - self.scroll;
        let text = |face, size: f32, line, color| Ink { face, size: size * u, line, color };
        let two_columns = w >= 640.0 * u;
        let gap = 44.0 * u;
        let col_w = if two_columns { (w - gap) / 2.0 } else { w };

        // ----- The rules, on the sky.
        // Its height is needed first, for the background behind the text.
        let bullet = text(Face::Text, 16.0, 1.5, INK);
        let indent = 20.0 * u;
        let heights = RULES.map(|r| self.rich(r, 0.0, 0.0, col_w - indent, bullet, false) + 9.0 * u);
        let mut first = RULES.len(); // how many rules go in the first column
        let tallest = |n: usize| heights[..n].iter().sum::<f32>().max(heights[n..].iter().sum());
        if two_columns {
            first = (1..RULES.len()).min_by(|&p, &q| tallest(p).total_cmp(&tallest(q))).unwrap_or(first);
        }
        let small = text(Face::Text, 15.0, 1.5, INK);
        let goods_top = top + 92.0 * u;
        let scale_top = goods_top + 146.0 * u;
        let rules_top = scale_top + 98.0 * u;
        let controls_top = rules_top + tallest(first) + 8.0 * u;
        let mut y = controls_top;
        for part in controls() {
            y += self.rich(part, 0.0, 0.0, w, small, false) + 9.0 * u;
        }
        let sea = y + 215.0 * u; // where the waves are
        if show {
            let under = Area { x: 0.0, y: sea, w: sw, h: 520.0 * u };
            draw_rectangle(0.0, b.header_h, sw, screen_height(), darker(DEEP, 0.60));
            gradient_rect(&under, 0.0, darker(DEEP, 1.25), darker(DEEP, 0.60));
            let sky = Area { x: 0.0, y: top, w: sw, h: sea + 6.0 * u - top };
            gradient_rect(&sky, 0.0, SKY, SKY_LOW);
            self.clouds(top, sea, time, u);
            self.rich("How to play", x, top + 24.0 * u, w, text(Face::Title, 42.0, 1.1, INK), true);
            self.goods(Area { x, y: goods_top, w, h: 126.0 * u }, u);
            self.scale(Area { x, y: scale_top, w, h: 82.0 * u }, u);
            let mut y = rules_top;
            for (i, rule) in RULES.iter().enumerate() {
                let second = i >= first;
                if i == first {
                    y = rules_top;
                }
                let cx = if second { x + col_w + gap } else { x };
                disc(cx + 5.0 * u, y + bullet.size * 0.76, 3.2 * u, INK);
                self.rich(rule, cx + indent, y, col_w - indent, bullet, true);
                y += heights[i];
            }
            let mut y = controls_top;
            for part in controls() {
                y += self.rich(part, x, y, w, small, true) + 9.0 * u;
            }
            self.ships(b, sea, time);
        }

        // ----- Under the waves.
        let mut y = sea + 44.0 * u;
        let title = text(Face::Title, 36.0, 1.12, FOAM);
        y += self.rich("Ignore the lean and she may go over", x, y, w, title, show) + 18.0 * u;
        let body = text(Face::Text, 16.0, 1.5, FOAM);
        y += self.rich(STORY[0], x, y, w, body, show) + 16.0 * u;
        for (label, ships) in CAPSIZED {
            if show {
                self.bar(label, ships, Area { x, y, w, h: 30.0 * u }, u);
            }
            y += 39.0 * u;
        }
        y += self.rich("Ships capsized, out of 200", x, y, w, text(Face::Bold, 16.0, 1.5, FOAM), show) + 10.0 * u;
        let pale = text(Face::Text, 15.0, 1.5, Color::new(0.84, 0.92, 0.94, 1.0));
        y += self.rich(STORY[1], x, y, w, pale, show);
        y + 48.0 * u - top
    }

    /// Faint clouds behind the text.
    fn clouds(&self, top: f32, sea: f32, time: f32, u: f32) {
        let wide = screen_width() + 400.0 * u;
        for i in 0..9 {
            let k = |m: f32| (i as f32 * m + 0.2).fract();
            let x = (k(0.618) * wide + time * (3.0 + 4.0 * k(0.37)) * u).rem_euclid(wide) - 200.0 * u;
            let y = mix(top, sea, 0.04 + 0.86 * k(0.754));
            for (dx, dy, r) in [(0.0, 0.0, 1.0), (70.0, -16.0, 1.25), (150.0, 4.0, 0.9), (75.0, 14.0, 1.4)] {
                let r = r * (70.0 + 40.0 * k(0.29)) * u;
                art().puff(vec2(x + dx * u, y + dy * u), r * 1.3, r * 0.62, with_alpha(WHITE, 0.50));
            }
        }
    }

    /// Tea, timber and iron, with what they weigh.
    fn goods(&self, a: Area, u: f32) {
        let name = Ink { face: Face::Bold, size: 18.0 * u, line: 1.0, color: INK };
        let note = Ink { face: Face::Text, size: 15.0 * u, ..name };
        for (i, (good, shape)) in Good::ALL.into_iter().zip([Shape::Corner, Shape::Cradle, Shape::Bar]).enumerate() {
            let cx = a.x + a.w * (i as f32 + 0.5) / 3.0;
            let w = (a.w / 3.0 - 16.0 * u).min(230.0 * u);
            let card = Area { x: cx - w / 2.0, y: a.y - 6.0 * u, w, h: 136.0 * u };
            gradient_rect(&card, 14.0 * u, with_alpha(WHITE, 0.62), with_alpha(WHITE, 0.30));
            draw_crate_at(vec2(cx, a.y + 38.0 * u), 28.0 * u, &shape.cells(), good);
            self.plain(good.name(), cx - self.width(good.name(), name) / 2.0, a.y + 94.0 * u, name);
            let short = w < 130.0 * u;
            let weighs = format!("weighs {}{}", good.weight(), if short { "" } else { " a square" });
            self.plain(&weighs, cx - self.width(&weighs, note) / 2.0, a.y + 115.0 * u, note);
        }
    }

    /// The gauge, with what its zones mean.
    fn scale(&self, a: Area, u: f32) {
        gradient_rect(&a, 14.0 * u, with_alpha(WHITE, 0.62), with_alpha(WHITE, 0.30));
        let bar = Area { x: a.x + 18.0 * u, y: a.y + 18.0 * u, w: a.w - 36.0 * u, h: 16.0 * u };
        draw_scale(&bar, u, -0.42, Some(0.08));
        let ink = Ink { face: Face::Bold, size: 14.0 * u, line: 1.0, color: INK };
        let narrow = a.w < 560.0 * u;
        let words = if narrow {
            ["Danger", "Level", "Danger"]
        } else {
            ["She may go over", "Level: rows count double", "She may go over"]
        };
        for (word, lean) in words.into_iter().zip([-1.16, 0.0, 1.16]) {
            let w = self.width(word, ink);
            let x = (on_scale(&bar, lean) - w / 2.0).clamp(bar.x, bar.x + bar.w - w);
            self.plain(word, x, a.y + 62.0 * u, ink);
        }
    }

    fn bar(&self, label: &str, ships: u32, a: Area, u: f32) {
        let ink = Ink { face: Face::Text, size: 16.0 * u, line: 1.0, color: FOAM };
        let base = a.y + a.h / 2.0;
        self.plain(label, a.x, base + ink.size * 0.35, ink);
        let (from, value_w) = (140.0 * u, 46.0 * u);
        let track = Area { x: a.x + from, w: a.w - from - value_w, ..a };
        groove(&track, 6.0 * u, u, TRACK);
        if ships > 0 {
            key(&Area { w: track.w * ships as f32 / 200.0, ..track }, 6.0 * u, u, CORAL);
        }
        let ink = Ink { face: Face::Bold, size: 19.0 * u, ..ink };
        let value = ships.to_string();
        self.plain(&value, a.x + a.w - self.width(&value, ink), base + ink.size * 0.35, ink);
    }

    /// Three ships on the waves between the two halves of the page: one loaded level and
    /// two that aren't.
    fn ships(&self, b: &Ui, sea: f32, time: f32) {
        let u = b.u;
        let (x, w) = content(b);
        // Each crate: its shape, turned how often, what's in it, and where it stands.
        type Load = [(Shape, i32, Good, i32); 6];
        use Good::{Iron, Tea, Timber};
        use Shape::{Bar, Boot, Corner, Cradle, Long, LongMirror};
        let to_the_left: Load = [
            (Long, 2, Iron, 0),
            (LongMirror, 2, Timber, 4),
            (Bar, 0, Timber, 0),
            (Boot, 2, Iron, 0),
            (Bar, 0, Tea, 8),
            (Corner, 3, Timber, 3),
        ];
        let level: Load = [
            (Cradle, 2, Timber, 0),
            (Cradle, 2, Timber, 9),
            (Long, 2, Iron, 4),
            (Bar, 0, Tea, 0),
            (Bar, 0, Tea, 9),
            (Corner, 3, Tea, 5),
        ];
        let to_the_right: Load = [
            (LongMirror, 2, Timber, 8),
            (Bar, 0, Iron, 9),
            (Cradle, 2, Tea, 3),
            (Boot, 2, Timber, 10),
            (Bar, 0, Timber, 6),
            (Corner, 2, Tea, 8),
        ];
        let loads = [(-1.0, to_the_left), (0.0, level), (0.75, to_the_right)];
        for (i, (lean, load)) in loads.into_iter().enumerate() {
            let mut heights = [H as i32; W]; // the top of what's in each column
            let mut crates: Vec<(Cells, Good, i32, i32)> = Vec::new();
            for (shape, turns, good, x) in load {
                let cells = mobe_keel::engine::turned(&shape.cells(), turns);
                let (wide, high) = extent(&cells);
                let floor = (x..x + wide).map(|c| heights[c as usize]).min().unwrap_or(H as i32);
                heights[x as usize..(x + wide) as usize].fill(floor - high);
                crates.push((cells, good, x, floor - high));
            }
            let at = vec2(x + w * (i as f32 + 0.5) / 3.0, sea + 4.0 * u);
            draw_small_ship(at, 7.2 * u, lean * 0.13, &crates, self.paint);
        }
        // The sea, over the bottom of the hulls.
        let sw = screen_width();
        let wave = |x: f32, lift: f32, len: f32, speed: f32| {
            sea - lift * u + ((x / u) / len * 2.0 * PI + time * speed).sin() * 3.0 * u
        };
        let top = |x: f32| wave(x, 0.0, 190.0, 0.5);
        let n = 160;
        let floor = sea + 90.0 * u;
        for k in 0..n {
            let (x0, x1) = (sw * k as f32 / n as f32, sw * (k + 1) as f32 / n as f32);
            // A lighter wave shows through behind the nearest one, which has foam along it.
            let pen = Pen::new(Vec2::ZERO, 1.0, 0.0);
            let back = |x: f32| wave(x, 7.0, 260.0, -0.4);
            let (pale, clear) = (with_alpha(TRACK, 0.75), with_alpha(TRACK, 0.35));
            pen.shaded([(x0, back(x0)), (x1, back(x1)), (x1, top(x1)), (x0, top(x0))], [pale, pale, clear, clear]);
            let (near, deep) = (darker(DEEP, 1.6), darker(DEEP, 1.10));
            pen.shaded([(x0, top(x0)), (x1, top(x1)), (x1, floor), (x0, floor)], [near, near, deep, deep]);
            draw_line(x0, top(x0), x1, top(x1), 2.0 * u, with_alpha(FOAM, 0.75));
        }
    }

    // ----- Text --------------------------------------------------------------------

    fn font(&self, face: Face) -> &Font {
        match face {
            Face::Title => &self.title,
            Face::Text => &self.text,
            Face::Bold => &self.bold,
        }
    }

    fn width(&self, text: &str, ink: Ink) -> f32 {
        measure_text(text, Some(self.font(ink.face)), ink.size.round() as u16, 1.0).width
    }

    /// One piece of text with its baseline at y.
    fn plain(&self, text: &str, x: f32, y: f32, ink: Ink) {
        let params = TextParams {
            font: Some(self.font(ink.face)),
            font_size: ink.size.round() as u16,
            color: ink.color,
            ..Default::default()
        };
        draw_text_ex(text, snap(x), snap(y), params);
    }

    /// Wrapped text, with words between ** in bold, and its top at y. Draws it if `show`.
    /// Returns its height.
    fn rich(&self, text: &str, x: f32, y: f32, w: f32, ink: Ink, show: bool) -> f32 {
        let line_h = ink.size * ink.line;
        let space = ink.size * 0.26;
        let (mut at, mut line) = (0.0, 0);
        for (i, part) in text.split("**").enumerate() {
            let ink = if i % 2 == 1 { Ink { face: Face::Bold, ..ink } } else { ink };
            for (k, word) in part.split(' ').enumerate() {
                if k > 0 {
                    at += space;
                }
                if word.is_empty() {
                    continue;
                }
                let width = self.width(word, ink);
                // Punctuation straight after bold words stays on their line.
                let joined = k == 0 && i > 0;
                if at + width > w && at > 0.0 && !joined {
                    at = 0.0;
                    line += 1;
                }
                if show {
                    let base = y + line_h * (line as f32 + 0.5) + ink.size * 0.35;
                    self.plain(word, x + at, base, ink);
                }
                at += width;
            }
        }
        line_h * (line + 1) as f32
    }
}

/// Where the page's content runs across the window: its left edge and width.
fn content(b: &Ui) -> (f32, f32) {
    let sw = screen_width();
    let w = (900.0 * b.u).min(sw - 2.0 * (sw * 0.04).max(20.0 * b.u));
    ((sw - w) / 2.0, w)
}
