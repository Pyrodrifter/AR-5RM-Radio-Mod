use super::list::{draw_list, Cache, ListSource};
use crate::app;
use crate::ui::fonts::FONT_5X8;
use crate::ui::fonts::MonoTextStyle;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use crate::ui::fonts::Text;

struct LauncherSource<'a, 'b>(&'a mut app::App<'b>);

impl<'a, 'b> ListSource for LauncherSource<'a, 'b> {
    fn row_count(&mut self) -> usize {
        self.0.launcher_item_count()
    }

    fn read_flash(&mut self, addr: u32, buf: &mut [u8]) {
        self.0.storage_mut().read_raw(addr, buf);
    }

    fn label(&mut self, index: usize, w: &mut dyn core::fmt::Write) {
        self.0.launcher_label_at(index, w);
    }

    fn value(&mut self, index: usize, w: &mut dyn core::fmt::Write) -> bool {
        if self.0.launcher_available_at(index) {
            false
        } else {
            let _ = w.write_str("----");
            true
        }
    }
}

pub fn draw_app_menu<D>(lcd: &mut D, app: &mut app::App, cache: &mut Cache)
where
    D: DrawTarget<Color = Rgb565>,
{
    let index = app.launcher_index();
    let mut source = LauncherSource(app);
    draw_list(lcd, "MENU", &mut source, index, false, cache);

    let err = crate::app::overlay::take_load_err();
    if err != 0 {
        use core::fmt::Write;
        let style = MonoTextStyle::new(&FONT_5X8, Rgb565::RED);
        let mut buf: crate::ui::TextBuf<16> = crate::ui::TextBuf::new();
        let _ = buf.write_str("LDERR ");
        super::num(&mut buf, err as u32, 1);
        Text::new(
            buf.as_str(),
            Point::new(2, crate::drivers::st7735::HEIGHT as i32 - 9),
            style,
        )
        .draw(lcd)
        .ok();
    }
}
