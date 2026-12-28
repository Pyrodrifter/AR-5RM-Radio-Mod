//! `--screens DIR` (and the first part of `--selftest DIR`): draws the
//! firmware's own screens in every state worth looking at, in all four loaded
//! themes, without building any app. Each home-screen state is also reached
//! from the one before it, as the radio does, and must come out the same as a
//! fresh draw.

use crate::app::{App, Modulation, Power, SubAudio};
use crate::ui::{self, anim, boot, cps, modes, scan, theme};
use crate::{emu, flash_map, nor_read_into, save_bmp};
use crate::hal::uptime::PINNED;
use std::path::Path;
use std::sync::atomic::Ordering::Relaxed;

/// One home-screen state: what it changes from the demo radio.
type State = (&'static str, fn(&mut App, &mut Radio));

/// What `App::tick` takes from outside.
struct Radio {
    settings: flash_map::Settings,
    ptt: bool,
    signal: bool,
}

fn long_name(app: &mut App, i: usize) {
    let s = &mut app.sides[i];
    s.name = *b"MOUNTAIN RPT";
    s.channel_mode = true;
    s.channel = 137;
    s.ch_rx_hz = 462_712_500;
    s.ch_tx_hz = 467_712_500;
    s.wide = false;
    s.power = Power::High;
    s.sub_rx = SubAudio::Dcs { code: 0o023, inverted: true };
    s.sub_tx = s.sub_rx;
}

fn vfo(app: &mut App, hz: u32) {
    let s = &mut app.sides[app.master];
    s.channel_mode = false;
    s.vfo_hz = hz;
}

fn channel(app: &mut App, num: u16) {
    let m = app.master;
    app.load_channel(m, num, &emu().nor);
    app.sides[m].channel_mode = true;
}

const STATES: &[State] = &[
    ("name", |a, _| channel(a, 0)),
    ("rx", |a, r| {
        channel(a, 1);
        r.signal = true;
        a.pinned.rssi_raw = Some(114);
    }),
    ("rx_s5", |a, r| {
        long_name(a, 0);
        r.signal = true;
        a.pinned.rssi_raw = Some(53);
    }),
    ("rx_s9", |a, r| {
        vfo(a, 446_006_250);
        a.sides[0].power = Power::Mid;
        a.sides[0].sub_tx = SubAudio::Ctcss(1035);
        a.sides[0].dir = 1;
        a.sides[0].offset_hz = 5_000_000;
        r.signal = true;
        a.pinned.rssi_raw = Some(77);
    }),
    ("rx_other", |a, r| {
        channel(a, 1);
        a.pinned.watching = Some(1);
        r.signal = true;
        a.pinned.rssi_raw = Some(92);
    }),
    ("two_names", |a, _| {
        long_name(a, 1);
        channel(a, 1);
    }),
    ("vfo", |a, _| vfo(a, 146_520_000)),
    ("entry", |a, _| {
        vfo(a, 146_520_000);
        a.input = [1, 4, 6, 0, 0, 0];
        a.input_len = 3;
    }),
    ("entry_ch", |a, _| {
        channel(a, 1);
        a.input = [1, 2, 0, 0, 0, 0];
        a.input_len = 2;
    }),
    ("tx", |a, r| {
        channel(a, 1);
        r.ptt = true;
    }),
    ("tx_vfo", |a, r| {
        vfo(a, 446_006_250);
        r.ptt = true;
    }),
    ("peak", |a, r| {
        channel(a, 4);
        a.pinned.peak = Some((0, -121));
        a.pinned.battery = (1, 671);
        a.pinned.power_save = true;
        a.pinned.mode = "GMRS";
        a.key_lock = true;
        r.settings.vox_switch = true;
    }),
    ("freq", |a, r| {
        long_name(a, 0);
        r.settings.channel_display_mode = 0;
        a.pinned.battery = (2, 742);
    }),
    ("reversed", |a, _| {
        channel(a, 1);
        a.sides[0].reversed = true;
        a.pinned.battery = (3, 765);
    }),
    ("side_b", |a, _| {
        long_name(a, 0);
        a.master = 1;
        vfo(a, 162_550_000);
        a.sides[1].modulation = Modulation::Usb;
    }),
    ("name_freq", |a, r| {
        long_name(a, 0);
        r.settings.channel_display_mode = 2;
    }),
    ("dtmf", |a, _| {
        channel(a, 0);
        a.pinned.dtmf = Some(&[1, 2, 3, 10, 14, 15]);
    }),
    ("no_channels", |a, _| {
        vfo(a, 146_520_000);
        a.pinned.notice = true;
    }),
    ("tx_prohibited", |a, r| {
        channel(a, 0);
        r.settings.tx_forbid = true;
        r.ptt = true;
    }),
];

fn build(state: &State, dual: bool, theme: u8) -> App<'static> {
    let mut radio = Radio {
        settings: flash_map::Settings { theme, dual_standby: dual, channel_display_mode: 1, ..flash_map::Settings::DEFAULT },
        ptt: false,
        signal: false,
    };
    let mut app = App::new(radio.settings, 146_520_000);
    app.pinned.rx_blink = Some(true);
    state.1(&mut app, &mut radio);
    app.tick(radio.settings, radio.ptt, radio.signal, 7);
    app
}

/// The startup animation in the emulated flash, if its header is good.
pub fn load_animation() -> Option<anim::Player> {
    let mut header = [0u8; 8];
    nor_read_into(anim::HEADER, &mut header);
    anim::Player::new(&header)
}

/// An animation region to test with: rings running out from the centre, with
/// a palette that brightens from frame to frame.
fn demo_animation(scale: usize, frames: usize) -> Vec<u8> {
    let (w, h) = (160 / scale, 128 / scale);
    let mut region = vec![0xFFu8; (anim::END - anim::BASE) as usize];
    for f in 0..frames {
        for c in 0..16 {
            let level = c * (f + frames) / (2 * frames);
            let color = ((level * 2) << 11 | (level * 5 / 2) << 5 | level / 3) as u16;
            region[f * 32 + c * 2..][..2].copy_from_slice(&color.to_le_bytes());
        }
        for i in 0..w * h {
            let (dx, dy) = ((i % w) as f32 + 0.5 - w as f32 / 2.0, (i / w) as f32 + 0.5 - h as f32 / 2.0);
            let turn = dx.hypot(dy) * scale as f32 / 32.0 - f as f32 / frames as f32;
            let c = (15.0 * (1.0 - turn.rem_euclid(1.0))) as u8;
            let byte = &mut region[0x1000 + (f * w * h + i) / 2];
            *byte = if i % 2 == 0 { c << 4 | 15 } else { *byte & 0xF0 | c };
        }
    }
    region[0xE00..0xE08].copy_from_slice(&[b'A', b'N', b'M', b'1', frames as u8, 6, 1, scale as u8]);
    region
}

/// Plays the loaded animation and one of each scale without waiting, with a
/// picture of the first, middle and last frames.
pub fn animations(dir: &Path) -> bool {
    let region = anim::BASE as usize..anim::END as usize;
    let loaded = emu().nor[region.clone()].to_vec();
    let mut ok = true;
    for (name, data, own) in [
        ("loaded", loaded.clone(), true),
        ("full", demo_animation(1, 16), false),
        ("half", demo_animation(2, 64), false),
    ] {
        emu().nor[region.clone()].copy_from_slice(&data);
        let Some(mut player) = load_animation() else {
            ok &= own;
            continue;
        };
        let frames = data[0xE04] as usize;
        for f in 0..frames {
            emu().fb.fill(0xF81F);
            while player.draw_line(emu(), &mut nor_read_into) {}
            ok &= own || !emu().fb.contains(&0xF81F);
            if [0, frames / 2, frames - 1].contains(&f) {
                save_bmp(&dir.join(format!("anim_{name}_{f:02}.bmp")), &emu().fb, 4).expect("save a screenshot");
            }
            for _ in 0..data[0xE05] {
                player.tick();
            }
        }
        println!("  {}    startup animation, {name}: {frames} frames", if ok { "ok" } else { "FAIL" });
    }
    emu().nor[region].copy_from_slice(&loaded);
    ok
}

/// A menu with long rows, values and one being typed.
struct Rows;

impl ui::list::ListSource for Rows {
    fn row_count(&mut self) -> usize {
        10
    }
    fn read_flash(&mut self, addr: u32, buf: &mut [u8]) {
        nor_read_into(addr, buf);
    }
    fn label(&mut self, index: usize, w: &mut dyn core::fmt::Write) {
        let labels = ["POWER", "CHANNEL DISPLAY", "NAME", "SQUELCH", "", "BACKLIGHT TIME", "STEP", "TONE", "MODE", "LAST"];
        w.write_str(labels[index]).ok();
    }
    fn value(&mut self, index: usize, w: &mut dyn core::fmt::Write) -> bool {
        let values = ["HIGH", "NAME+FREQ", "MOUNTAIN RPT", "3", "146.52000", "ALWAYS ON", "12.5K", "", "FM", "OFF"];
        w.write_str(values[index]).ok();
        !values[index].is_empty()
    }
    fn cursor(&mut self, index: usize) -> Option<usize> {
        matches!(index, 2 | 4).then_some(2)
    }
}

/// Walks through `Rows`, comparing each step with a fresh draw.
fn menu(t: u8, shot: &dyn Fn(String)) -> bool {
    let mut running = ui::list::Cache::new();
    let mut last: Option<Vec<u16>> = None;
    let mut ok = true;
    for (step, (selected, arrows)) in [(0, false), (1, false), (1, true), (2, false), (4, false), (5, true), (9, false), (8, true), (0, true)].into_iter().enumerate() {
        if let Some(fb) = last.take() {
            emu().fb = fb;
        }
        ui::list::draw_list(emu(), "TEST MENU", &mut Rows, selected, arrows, &mut running);
        let stepped = emu().fb.clone();
        // Over two colours, so a pixel left unpainted differs from one of them.
        let [fresh, other] = [0xF81F, 0x07E0].map(|under| {
            emu().fb.fill(under);
            ui::list::draw_list(emu(), "TEST MENU", &mut Rows, selected, arrows, &mut ui::list::Cache::new());
            emu().fb.clone()
        });
        if t == 0 {
            shot(format!("list_{step}"));
        }
        if stepped != fresh || fresh != other {
            println!("  FAIL  menu step {step}: differs from a fresh draw");
            ok = false;
        }
        last = Some(stepped);
    }
    ok
}

/// Returns whether every incremental draw matched a fresh one.
pub fn screens(dir: &Path) -> bool {
    std::fs::create_dir_all(dir).ok();
    let mut ok = true;
    let shot = |name: String| save_bmp(&dir.join(name + ".bmp"), &emu().fb, 4).expect("save a screenshot");
    for t in 0..theme::COUNT {
        theme::load(t, &mut nor_read_into);
        for dual in [false, true] {
            let layout = if dual { "dual" } else { "single" };
            let mut running = ui::HomeCache::new();
            let mut last: Option<Vec<u16>> = None;
            // Calls coming and going for as long as a graph shows.
            let mut second = 1;
            let mut wait = |n: u32| {
                second += n;
                PINNED.store(second * 10_000, Relaxed);
            };
            for s in 0..200 {
                let level = [0, 0, 0, 70, 95, 108, 101, 112, 104, 0, 0, 82, 88, 60, 0, 0, 0, 99, 114, 109][s / 4 % 20];
                let mut app = build(&STATES[0], dual, t);
                app.pinned.rssi_raw = Some(level + s as u16 * 7 % 5);
                let settings = *app.settings();
                app.tick(settings, false, level > 0, 7);
                wait(1);
                ui::draw_home(emu(), &mut app, &mut running);
            }
            running.forget();
            for state in STATES {
                wait(if state.0 == "vfo" { 42 } else { 1 });
                let mut app = build(state, dual, t);
                if let Some(fb) = last.take() {
                    emu().fb = fb;
                }
                ui::draw_home(emu(), &mut app, &mut running);
                let stepped = emu().fb.clone();
                emu().fb.fill(0xF81F);
                running.fresh(|cache| ui::draw_home(emu(), &mut app, cache));
                shot(format!("home{t}_{layout}_{}", state.0));
                if stepped != emu().fb {
                    let i = (0..stepped.len()).find(|&i| stepped[i] != emu().fb[i]).unwrap();
                    println!("  FAIL  {layout} {}: differs from a fresh draw at {},{}", state.0, i % 160, i / 160);
                    ok = false;
                }
                last = Some(stepped);
            }
        }

        let mut app = build(&STATES[1], false, t);
        scan::draw_scan(emu(), &app, &mut scan::Cache::new());
        shot(format!("scan{t}_channel"));
        app.sides[0].channel_mode = false;
        app.pinned.mode = "RANGE";
        scan::draw_scan(emu(), &app, &mut scan::Cache::new());
        shot(format!("scan{t}_range"));
        modes::draw_menu(emu(), &mut app, &mut ui::list::Cache::new());
        shot(format!("modes{t}"));
        ok &= menu(t, &shot);
        modes::draw_range(emu(), &mut app, &mut modes::RangeCache::new());
        shot(format!("range{t}_start"));
        app.pinned.range_typed = "147.5--";
        app.pinned.range_err = true;
        modes::draw_range(emu(), &mut app, &mut modes::RangeCache::new());
        shot(format!("range{t}_stop"));
    }
    theme::load(0, &mut nor_read_into);
    let settings = flash_map::Settings::DEFAULT;
    boot::draw_message(emu(), &settings, 790, 4, 0x4819);
    shot("boot_message".into());
    cps::draw_programming(emu());
    shot("cps".into());
    println!("  {}    firmware screens: {} home states, single and dual, {} themes", if ok { "ok" } else { "FAIL" }, STATES.len(), theme::COUNT);
    ok & animations(dir)
}
