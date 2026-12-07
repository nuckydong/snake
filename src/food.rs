use crate::prelude::*;
const EDGE_OF_X: i32 = 15;
const EDGE_OF_Y: i32 = 10;
pub struct Food {
    x: i32,
    y: i32,
    alive: bool,
}

impl Food {
    fn get_random_pos() -> Point {
        // 勿把食物生产到边际
        let mut random_gen = RandomNumberGenerator::new();
        let random_x = random_gen.range(EDGE_OF_X, MAP_INNER_WIDTH - EDGE_OF_X);
        let random_y = random_gen.range(EDGE_OF_Y, MAP_INNER_HEIGHT - EDGE_OF_Y);
        Point {
            x: random_x,
            y: random_y,
        }
    }
    pub fn new() -> Self {
        let pos = Food::get_random_pos();
        Self {
            x: pos.x,
            y: pos.y,
            alive: true,
        }
    }

    pub fn render(&self, ctx: &mut BTerm) {
        if self.alive {
            ctx.set(self.x, self.y, RED, BLACK, to_cp437('%'))
        }
    }

    pub fn is_alive(&self) -> bool {
        self.alive
    }

    pub fn reborn(&mut self) {
        self.alive = true;
        let pos = Food::get_random_pos();
        self.x = pos.x;
        self.y = pos.y;
    }

    pub fn dead(&mut self) {
        // 食物被吃掉了 就不再渲染了
        self.alive = false;
    }

    pub fn get_pos(&self) -> Point {
        Point::new(self.x, self.y)
    }
}
