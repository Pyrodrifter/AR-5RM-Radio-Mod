use crate::ui::fonts::FONT_9X18;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use embedded_graphics::text::Text;

pub fn draw_programming<D>(target: &mut D)
where
    D: DrawTarget<Color = Rgb565>,
{
    target.fill_solid(&Rectangle::new(Point::new(0, 0), Size::new(super::SCREEN_W as u32, super::SCREEN_H as u32)), Rgb565::BLACK)
        .ok();

    let style = MonoTextStyle::new(&FONT_9X18, Rgb565::WHITE);
    Text::new("CPS", Point::new(64, 40), style)
        .draw(target)
        .ok();
    Text::new("PROGRAMMING", Point::new(16, 72), style)
        .draw(target)
        .ok();
}
