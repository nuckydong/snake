use crate::food::Food;
use crate::prelude::*;

const MOVE_STEP: i32 = 1;
// 速度增长率
const VELOCITY_GROW_RATE: f32 = 0.05f32;
// 蛇的身体元素
#[derive(Debug, Clone)]
struct Cell {
    x: i32,
    y: i32,
}
impl Cell {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}
/*
   蛇的方向
 */
enum Direction {
    UP,
    DOWN,
    LEFT,
    RIGHT,
}

pub struct Snake {
    body: Vec<Cell>,
    velocity: f32,        // 移动速度
    velocity_stage: i32,  // 速度档位
    offset: f32,          // 偏移量(临时计数器)
    direction: Direction, // 方向 头部方向
}

impl Snake {
    pub fn new(velocity: f32) -> Self {
        // 蛇蛇先在中点 初始只有一个头块
        let header = Cell::new(SCREEN_WIDTH / 2, SCREEN_HEIGHT / 2);
        Self {
            body: vec![header],
            velocity,
            offset: 0.0f32,
            direction: Direction::LEFT,
            velocity_stage: 0,
        }
    }

    fn hit_edge(&self) -> bool {
        let head = &self.body[0];
        head.x <= 0 || head.x >= SCREEN_WIDTH || head.y <= 0 || head.y >= SCREEN_HEIGHT
    }

    fn hit_self(&self) -> bool {
        if self.body.len() <= 1 {
            return false;
        }
        //头追尾或者干到其它部位了
        let head = &self.body[0];
        for i in 1..self.body.len() {
            if self.body[i].x == head.x && self.body[i].y == head.y {
                return true;
            }
        }
        false
    }

    // 控制蛇的速度，默认刷新率太快
    fn can_move(&mut self) -> bool {
        self.offset += self.velocity;
        if self.offset >= MOVE_STEP as f32 {
            self.offset -= MOVE_STEP as f32; //缓存归零
            true
        } else {
            false
        }
    }

    // 蛇蛇加速
    pub fn velocity_up(&mut self, stage: i32) {
        // 传入的等级要大于当前的等级速度增加
        if self.velocity_stage < stage {
            self.velocity += VELOCITY_GROW_RATE;
            self.velocity_stage += 1;
        }
    }

    pub fn auto_move(&mut self) -> bool {
        // 方向仅控制header
        // 其它部位应该按照header的轨迹跟随
        // 控制蛇的运动速度
        // 判定当前帧是否可以移动
        if !self.can_move() {
            return false;
        }
        let old_positions = self.body.clone(); // 复制老坐标
        // 移动头部
        match self.direction {
            Direction::UP => self.body[0].y -= MOVE_STEP,
            Direction::DOWN => self.body[0].y += MOVE_STEP,
            Direction::LEFT => self.body[0].x -= MOVE_STEP,
            Direction::RIGHT => self.body[0].x += MOVE_STEP,
        }
        // 吃到自己了
        if self.hit_self() {
            return true;
        };
        // 撞墙了
        if self.hit_edge() {
            return true;
        }
        //只有蛇头就不必往下了
        if self.body.len() <= 1 {
            return false;
        }
        // 身体跟随前一节移动前的位置
        for i in 1..self.body.len() {
            self.body[i].x = old_positions[i - 1].x;
            self.body[i].y = old_positions[i - 1].y;
        }
        false
    }

    pub fn change_direction(&mut self, ctx: &mut BTerm) {
        // 控制蛇的行走方向
        if let Some(key) = ctx.key {
            match key {
                VirtualKeyCode::Up => self.direction = Direction::UP,
                VirtualKeyCode::Down => self.direction = Direction::DOWN,
                VirtualKeyCode::Left => self.direction = Direction::LEFT,
                VirtualKeyCode::Right => self.direction = Direction::RIGHT,
                _ => {}
            }
        }
    }

    fn get_header_pos(&self) -> Point {
        Point::new(self.body[0].x, self.body[0].y)
    }

    pub fn eat_grow(&mut self, food: &mut Food) -> bool {
        let head_pos = self.get_header_pos();
        let food_pos = food.get_pos();
        if head_pos.x == food_pos.x && head_pos.y == food_pos.y {
            food.dead();
            //蛇蛇命中食物，蛇蛇成长
            let body = &mut self.body;
            match self.direction {
                // 如果当前蛇的方向是网上走的 那么新增的身体应该是x一致，y+1
                Direction::UP => body.push(Cell::new(head_pos.x, head_pos.y + 1)),
                Direction::DOWN => body.push(Cell::new(head_pos.x, head_pos.y - 1)),
                Direction::LEFT => body.push(Cell::new(head_pos.x + 1, head_pos.y)),
                Direction::RIGHT => body.push(Cell::new(head_pos.x - 1, head_pos.y)),
            }
            true
        } else {
            false
        }
    }

    // 画蛇
    pub fn render(&self, ctx: &mut BTerm) {
        let len = self.body.len();
        for i in 0..len {
            if i == 0 {
                // 蛇头单独绘制
                ctx.set(self.body[i].x, self.body[i].y, YELLOW, BLACK, to_cp437('@'));
            } else  {
                ctx.set(self.body[i].x, self.body[i].y, GREEN, BLACK, to_cp437('*'));
            }
        }
    }
}
