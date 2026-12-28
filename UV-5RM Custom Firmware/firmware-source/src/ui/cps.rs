use crate::ui::fonts::FONT_9X18;
use crate::ui::fonts::MonoTextStyle;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use crate::ui::fonts::Text;

pub fn draw_programming<D>(target: &mut D)
where
    D: DrawTarget<Color = Rgb565>,
{
    target.fill_solid(&Rectangle::new(Point::new(0, 0), Size::new(160, 128)), super::theme::t().bg)
        .ok();

    let style = MonoTextStyle::new(&FONT_9X18, super::theme::t().text);
    Text::new("CPS", Point::new(66, 56), style)
        .draw(target)
        .ok();
    Text::new("PROGRAMMING", Point::new(30, 80), style)
        .draw(target)
        .ok();
}
