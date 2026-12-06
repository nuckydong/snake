mod food;
mod snake;

mod prelude {
    pub use bracket_lib::prelude::*;
    pub const SCREEN_WIDTH: i32 = 60;
    pub const SCREEN_HEIGHT: i32 = 40;
    pub use crate::food::Food;
    pub use crate::snake::*;
}

use prelude::*;

fn main() {
    let context = BTermBuilder::simple(SCREEN_WIDTH, SCREEN_HEIGHT)
        .expect("初始化窗口失败")
        .with_title("贪吃蛇")
        .with_fullscreen(false)
        .with_fitscreen(false)
        .with_fps_cap(60.0) // 60fps 刷新率 )
        .build()
        .expect("初始化窗口失败");
    main_loop(context, State::new()).expect("启动失败");
}

struct State {
    snake: Option<Snake>,
    food: Option<Food>,
    mode: GameMode,
    score: i32,
}

// 主控状态
enum GameMode {
    Menu,
    Playing,
    End,
}

impl State {
    fn new() -> Self {
        Self {
            // 初始先是菜单
            mode: GameMode::Menu,
            // 初始化放在play中
            snake: None,
            food: None,
            score: 0,
        }
    }

    fn main_menu(&mut self, ctx: &mut BTerm) {
        ctx.cls();
        ctx.print_centered(5, "Welcome to Snake!");
        ctx.print_centered(8, "(P) Press P to play!");
        ctx.print_centered(9, "(Q) Press Q to quit!");
        if let Some(key) = ctx.key {
            match key {
                VirtualKeyCode::P => self.restart(),
                VirtualKeyCode::Q => ctx.quitting = true,
                _ => {}
            }
        }
    }
    // 统一走这里初始渲染，包括第一次开始
    fn restart(&mut self) {
        self.score = 0; //分数从头开始计数
        self.snake = Some(Snake::new(0.05f32));
        self.mode = GameMode::Playing;
        self.food = Some(Food::new());
    }

    fn play(&mut self, ctx: &mut BTerm) {
        ctx.cls_bg(LIGHT_BLUE);
        // TODO 可以设置蛇的生命不止一次，然后还可以设置一个分数当前Stage的header面板

        let snake = self.snake.as_mut().unwrap();
        snake.render(ctx);

        if self.score >= 25 {
            snake.velocity_up(5);
        } else if self.score >= 20 {
            snake.velocity_up(4);
        } else if self.score >= 15 {
            snake.velocity_up(3);
        } else if self.score >= 10 {
            snake.velocity_up(2);
        } else if self.score >= 5 {
            snake.velocity_up(1);
        }

        let hit = snake.auto_move();
        if hit {
            self.mode = GameMode::End;
        }
        snake.change_direction(ctx);

        let food = self.food.as_mut().unwrap();
        food.render(ctx);
        if food.is_alive() {
            let grow_up = snake.eat_grow(food);
            if grow_up {
                self.score += 1; // 得一分
                //食物被蛇吃掉了;重置食物坐标和状态
                food.reborn()
            }
        }
    }

    fn dead(&mut self, ctx: &mut BTerm) {
        ctx.cls();
        ctx.print_color_centered(5, RED, BLACK, "GAME OVER");
        ctx.print_centered(8, &format!("TOTAL: {} points", self.score));

        ctx.print_centered(10, "   (P) Press P to restart!");
        ctx.print_centered(14, "(Q) Press Q to quit!");

        if let Some(key) = ctx.key {
            match key {
                VirtualKeyCode::P => self.restart(),
                VirtualKeyCode::Q => ctx.quitting = true,
                _ => {}
            }
        }
    }
}

impl GameState for State {
    fn tick(&mut self, ctx: &mut BTerm) {
        #[cfg(windows)]
        match self.mode {
            GameMode::Menu => {
                self.main_menu(ctx);
            }
            GameMode::Playing => {
                self.play(ctx);
            }
            GameMode::End => {
                self.dead(ctx);
            }
        }
    }
}
