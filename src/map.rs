use crate::prelude::*;
pub struct Map {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

impl Map {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn render(&self, ctx: &mut BTerm) {
        ctx.draw_box(self.x, self.y, self.width, self.height, YELLOW, WHITE);
    }
}
