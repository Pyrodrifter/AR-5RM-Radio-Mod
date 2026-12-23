//! RADIO TALK: the spelling alphabet, Q codes, signal reports and what people say on the
//! air, to look up while you're talking.

use app_theme::title;
use bf5rh_abi::{Api, AppEvent, AppResult};
use game_kit::*;

const ROWS: usize = 8;
const ROW_Y: i16 = 17;
const ROW_H: i16 = 12;

/// The right column's place, and lines with what to say, a bar and its meaning.
struct Page {
    name: &'static [u8],
    x: i16,
    lines: &'static [u8],
}

static PAGES: [Page; 4] = [
    Page {
        name: b"ALPHABET",
        x: 32,
        lines: b"A|ALFA
B|BRAVO
C|CHARLIE
D|DELTA
E|ECHO
F|FOXTROT
G|GOLF
H|HOTEL
I|INDIA
J|JULIETT
K|KILO
L|LIMA
M|MIKE
N|NOVEMBER
O|OSCAR
P|PAPA
Q|QUEBEC
R|ROMEO
S|SIERRA
T|TANGO
U|UNIFORM
V|VICTOR
W|WHISKEY
X|X-RAY
Y|YANKEE
Z|ZULU
3|TREE
4|FOWER
5|FIFE
9|NINER",
    },
    Page {
        name: b"Q CODES",
        x: 36,
        lines: b"QRL|IT'S IN USE
QRM|SOMEONE INTERFERES
QRN|STATIC
QRO|MORE POWER
QRP|LOW POWER
QRQ|SEND FASTER
QRS|SEND SLOWER
QRT|I'M STOPPING
QRV|I'M READY
QRX|WAIT
QRZ|WHO IS CALLING ME?
QSB|SIGNAL IS FADING
QSL|RECEIVED
QSO|A CONTACT
QSP|PASS A MESSAGE ON
QSY|CHANGE FREQUENCY
QTH|LOCATION
QTR|THE TIME",
    },
    Page {
        name: b"REPORTS",
        x: 32,
        lines: b"R 5|EASY TO UNDERSTAND
R 4|LITTLE TROUBLE
R 3|HARD WORK
R 2|A WORD HERE, THERE
R 1|CAN'T UNDERSTAND
S 9|VERY STRONG
S 7|FAIRLY STRONG
S 5|FAIRLY GOOD
S 3|WEAK
S 1|HARDLY THERE
59|LOUD AND CLEAR
+20|20 DB OVER S 9",
    },
    Page {
        name: b"ON THE AIR",
        x: 62,
        lines: b"ROGER|HEARD IT ALL
WILCO|I WILL DO IT
OVER|YOUR TURN
OUT|I'M DONE
SAY AGAIN|REPEAT THAT
STAND BY|WAIT
BREAK|LET ME IN
CQ|CALLING ANYONE
73|BEST WISHES
88|LOVE, KISSES
SILENT|LISTEN ONLY
MAYDAY|LIFE IN DANGER
PAN-PAN|URGENT
SECURITE|SAFETY NEWS",
    },
];

struct State {
    page: usize,
    top: usize,
    dirty: bool,
}

static mut STATE: State = State { page: 0, top: 0, dirty: true };

fn count(page: usize) -> usize {
    PAGES[page].lines.iter().filter(|&&c| c == 10).count() + 1
}

pub fn entry(api: &Api, ev: AppEvent) -> AppResult {
    let s = unsafe { &mut *core::ptr::addr_of_mut!(STATE) };
    match ev {
        AppEvent::Enter => open(s, 0),
        AppEvent::Key { id: KEY_EXIT, kind: SINGLE } => return AppResult::Exit,
        AppEvent::Key { id, kind: PRESS | REPEAT } => match id {
            KEY_UP if s.top > 0 => {
                s.top -= 1;
                s.dirty = true;
            }
            KEY_DOWN if s.top + ROWS < count(s.page) => {
                s.top += 1;
                s.dirty = true;
            }
            KEY_MENU => open(s, (s.page + 1) % PAGES.len()),
            1..=4 => open(s, id as usize - 1),
            _ => {}
        },
        AppEvent::Draw if s.dirty => {
            s.dirty = false;
            draw(api, s);
        }
        _ => {}
    }
    AppResult::Continue
}

fn open(s: &mut State, page: usize) {
    *s = State { page, top: 0, dirty: true };
}

fn draw(api: &Api, s: &State) {
    let p = pal();
    let page = &PAGES[s.page];
    (api.fill_rect)(0, 14, W as u16, H as u16 - 14, p.bg);
    let at = Line::new().n(api, s.page as u32 + 1).s(b"/4");
    title(api, page.name, at.as_bytes());
    for (i, line) in page.lines.split(|&c| c == 10).skip(s.top).take(ROWS).enumerate() {
        let y = ROW_Y + i as i16 * ROW_H;
        let mut parts = line.split(|&c| c == b'|');
        text(api, 8, y, parts.next().unwrap_or(b""), p.accent, p.bg, F6);
        text(api, page.x, y, parts.next().unwrap_or(b""), p.text, p.bg, F6);
    }
    // How far down the list this is.
    let n = count(s.page);
    let track = ROWS as i16 * ROW_H;
    if n > ROWS {
        let len = track * ROWS as i16 / n as i16;
        let y = (track - len) * s.top as i16 / (n - ROWS) as i16;
        (api.fill_rect)(W - 3, ROW_Y, 2, track as u16, p.card_hi);
        (api.fill_rect)(W - 3, ROW_Y + y, 2, len as u16, p.accent);
    }
    text(api, 8, H - 11, b"ARROWS SCROLL MENU PAGE", p.dim, p.bg, F6);
}
