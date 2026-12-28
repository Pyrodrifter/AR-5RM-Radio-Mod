use super::overlay;
use super::{scan, App};
use cortex_m::peripheral::SYST;

pub(super) const POWER_CODE: u8 = 7;
pub(super) const LIGHT_CODE: u8 = 8;
/// TEXT's key code. Upstream uses 5, which is FM RADIO on the AR-5RM.
pub(super) const TEXT_CODE: u8 = 12;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyFunction {
    None,
    WideNarrow,
    Monitor,
    Mode,
    TxTone,
    /// Opens the installed app named "FM" (broadcast radio is an app now).
    #[cfg(feature = "ar5rm-nrf")]
    FmRadio,
    #[cfg(feature = "ar5rm-nrf")]
    DayNight,
    Scan,
    Power,
    Flashlight,
    Reverse,
    OpenText,
}

impl KeyFunction {
    pub fn label(self) -> &'static str {
        match self {
            KeyFunction::None => "NONE",
            KeyFunction::WideNarrow => "WIDE/NAR",
            KeyFunction::Monitor => "MONITOR",
            KeyFunction::Mode => "MODE",
            KeyFunction::TxTone => "TX TONE",
            #[cfg(feature = "ar5rm-nrf")]
            KeyFunction::FmRadio => "FM RADIO",
            #[cfg(feature = "ar5rm-nrf")]
            KeyFunction::DayNight => "DAY/NIGHT",
            KeyFunction::Scan => "SCAN",
            KeyFunction::Power => "POWER",
            KeyFunction::Flashlight => "LIGHT",
            KeyFunction::Reverse => "REVERSE",
            KeyFunction::OpenText => "TEXT",
        }
    }
}

pub(super) fn from_u8(v: u8) -> KeyFunction {
    match v {
        1 => KeyFunction::WideNarrow,
        2 => KeyFunction::Monitor,
        3 => KeyFunction::Mode,
        4 => KeyFunction::TxTone,
        #[cfg(feature = "ar5rm-nrf")]
        5 => KeyFunction::FmRadio,
        6 => KeyFunction::Scan,
        POWER_CODE => KeyFunction::Power,
        LIGHT_CODE => KeyFunction::Flashlight,
        // 9 => search (now app)
        10 => KeyFunction::Reverse,
        #[cfg(feature = "ar5rm-nrf")]
        11 => KeyFunction::DayNight,
        TEXT_CODE => KeyFunction::OpenText,
        _ => KeyFunction::None,
    }
}

#[cfg_attr(feature = "ar5rm-nrf", inline(never))]
pub(super) fn invoke(app: &mut App, syst: &mut SYST, func: KeyFunction) {
    // Side keys still work under key lock, but no key could end a scan or
    // close an app then, so those don't start.
    let opens = match func {
        #[cfg(feature = "ar5rm-nrf")]
        KeyFunction::FmRadio => true,
        KeyFunction::Scan | KeyFunction::OpenText => true,
        _ => false,
    };
    if opens && app.key_lock {
        return;
    }
    match func {
        KeyFunction::None | KeyFunction::TxTone => {}
        KeyFunction::WideNarrow => app.toggle_wide_narrow(syst),
        KeyFunction::Monitor => app.radio.toggle_monitor(),
        KeyFunction::Mode => app.toggle_modulation(syst),
        // Does nothing when no FM app is installed. The UV-5RM image has no
        // flash left for this yet, so there 5 still means NONE.
        #[cfg(feature = "ar5rm-nrf")]
        KeyFunction::FmRadio => overlay::enter_named(app, syst, "FM"),
        #[cfg(feature = "ar5rm-nrf")]
        KeyFunction::DayNight => {
            if app.settings.theme == 3 {
                app.settings.theme = app.settings.dark_theme.min(2);
            } else {
                app.settings.dark_theme = app.settings.theme.min(2);
                app.settings.theme = 3;
            }
            app.save_settings();
        }
        KeyFunction::OpenText => {
            #[cfg(feature = "ar5rm-nrf")]
            overlay::enter_named(app, syst, "TEXT");
            // UV-5RM has no flash for the lookup: TEXT is in menu slot 7.
            #[cfg(not(feature = "ar5rm-nrf"))]
            overlay::enter(app, syst, 7);
        }
        KeyFunction::Scan => scan::enter(app, syst),
        KeyFunction::Power => app.toggle_power(syst),
        KeyFunction::Flashlight => app.flashlight.toggle(),
        // TODO: search
        KeyFunction::Reverse => app.toggle_reverse(syst),
    }
}
