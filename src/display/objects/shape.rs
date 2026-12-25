use crate::display::{color::RGB565, objects::Drawable};
use nalgebra::Vector2;

pub struct DisplayRect {
    pub pos: Vector2<u16>,
    pub size: Vector2<u16>,
    pub rounding: u16,
    pub color: RGB565,
    pub opacity: u8,
}
impl DisplayRect {
    pub fn new(
        pos: impl Into<Vector2<u16>>,
        size: impl Into<Vector2<u16>>,
        color: RGB565,
        opacity: u8,
    ) -> Self {
        DisplayRect {
            color,
            rounding: 0,
            pos: pos.into(),
            size: size.into(),
            opacity,
        }
    }
    pub fn new_rounded(
        pos: impl Into<Vector2<u16>>,
        size: impl Into<Vector2<u16>>,
        color: RGB565,
        opacity: u8,
        rounding: u16,
    ) -> Self {
        let mut display_rect = DisplayRect::new(pos, size, color, opacity);
        display_rect.rounding = rounding;

        display_rect
    }
}
impl Drawable for DisplayRect {
    fn draw(&self, line_buf: &mut [RGB565; 410], line_buf_y: u16) {
        if self.pos.y < line_buf_y || line_buf_y > self.pos.y + self.size.y {
            return;
        }
        for x in self.pos.x..self.pos.x + self.size.x {
            if self.rounding != 0 {
                for (rounding_center, corner_pos) in [
                    (
                        Vector2::new(self.rounding, self.rounding),
                        Vector2::new(0, 0),
                    ),
                    (
                        Vector2::new(self.size.x - self.rounding, self.rounding),
                        Vector2::new(self.size.x - self.rounding, 0),
                    ),
                    (
                        Vector2::new(self.rounding, self.size.y - self.rounding),
                        Vector2::new(0, self.size.y - self.rounding),
                    ),
                    (
                        Vector2::new(self.size.x - self.rounding, self.size.y - self.rounding),
                        Vector2::new(self.size.x - self.rounding, self.size.y - self.rounding),
                    ),
                ] {
                    let (rounding_center, corner_pos) =
                        (rounding_center + self.pos, corner_pos + self.pos);
                    // if in corner area
                    if self.pos.x >= corner_pos.x
                        && self.pos.x < corner_pos.x + self.rounding
                        && self.pos.y >= corner_pos.y
                        && self.pos.y < corner_pos.y + self.rounding
                    {
                        let dist_to_corner = rounding_center - self.pos;
                        // if within rounding radius, draw 
                        if dist_to_corner.dot(&dist_to_corner) <= self.rounding.pow(2) {
                            line_buf[x as usize] =
                                line_buf[x as usize].overlayed_with(self.color, self.opacity);
                            break;
                        }
                        break;
                    } else {
                        line_buf[x as usize] =
                            line_buf[x as usize].overlayed_with(self.color, self.opacity);
                    }
                }

                line_buf[x as usize] =
                    line_buf[x as usize].overlayed_with(self.color, self.opacity);
            }
        }
    }
}
