use std::fmt::format;

use ::rand::Rng;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_string(),
        window_width: 600,
        window_height: 600,
        window_resizable: false,
        ..Default::default()
    }
}

fn spawn_food(snake: &Vec<SnakeSegment>) -> Food {
    let mut rng = ::rand::thread_rng();

    loop {
        let x = rng.gen_range(0..GRID_WIDTH);
        let y = rng.gen_range(0..GRID_HEIGHT);

        let occupied = snake.iter().any(|segment| segment.x == x && segment.y == y);

        if !occupied {
            return Food { x, y };
        }
    }
}

const CELL_SIZE: f32 = 30.0;
const GRID_WIDTH: i32 = 20;
const GRID_HEIGHT: i32 = 20;

struct SnakeSegment {
    x: i32,
    y: i32,
}

struct Food {
    x: i32,
    y: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

enum GameState {
    Playing,
    GameOver(String),
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut snake: Vec<SnakeSegment> = vec![
        SnakeSegment { x: 5, y: 5 },
        SnakeSegment { x: 4, y: 5 },
        SnakeSegment { x: 3, y: 5 },
    ];

    let mut direction = Direction::Right;

    let mut last_update = get_time();
    let move_interval = 0.15;

    let mut state = GameState::Playing;

    let mut food = spawn_food(&snake);

    loop {
        match &state {
            GameState::Playing => {
                clear_background(WHITE);

                if is_key_pressed(KeyCode::Up) && direction != Direction::Down {
                    direction = Direction::Up;
                }
                if is_key_pressed(KeyCode::Down) && direction != Direction::Up {
                    direction = Direction::Down;
                }
                if is_key_pressed(KeyCode::Left) && direction != Direction::Right {
                    direction = Direction::Left;
                }
                if is_key_pressed(KeyCode::Right) && direction != Direction::Left {
                    direction = Direction::Right;
                }

                let score = snake.len() - 3;
                draw_text(&format!("Score: {}", score), 10.0, 30.0, 30.0, BLACK);

                let current_interval = (move_interval - (score as f64 * 0.005)).max(0.05);

                if get_time() - last_update > current_interval {
                    last_update = get_time();

                    let head = &snake[0];

                    let mut new_head = SnakeSegment {
                        x: head.x,
                        y: head.y,
                    };

                    match direction {
                        Direction::Up => new_head.y -= 1,
                        Direction::Down => new_head.y += 1,
                        Direction::Left => new_head.x -= 1,
                        Direction::Right => new_head.x += 1,
                    }

                    let ate_food = new_head.x == food.x && new_head.y == food.y;

                    if new_head.x < 0
                        || new_head.x >= GRID_WIDTH
                        || new_head.y < 0
                        || new_head.y >= GRID_HEIGHT
                        || snake
                            .iter()
                            .any(|segment| segment.x == new_head.x && segment.y == new_head.y)
                    {
                        state = GameState::GameOver("You Lose!".to_string());
                    } else {
                        snake.insert(0, new_head);
                        if ate_food {
                            food = spawn_food(&snake);
                        } else {
                            snake.pop();
                        }
                    }
                }

                for (i, segment) in snake.iter().enumerate() {
                    let color = if i == 0 { DARKGREEN } else { GREEN };
                    draw_rectangle(
                        segment.x as f32 * CELL_SIZE,
                        segment.y as f32 * CELL_SIZE,
                        CELL_SIZE,
                        CELL_SIZE,
                        color,
                    );
                }

                draw_rectangle(
                    food.x as f32 * CELL_SIZE,
                    food.y as f32 * CELL_SIZE,
                    CELL_SIZE,
                    CELL_SIZE,
                    RED,
                );

                next_frame().await
            }
            GameState::GameOver(message) => {
                clear_background(RED);
                let text: &str = message; // use the real message, not a hardcoded string
                let font_size: f32 = 120.0;
                let text_size: TextDimensions = measure_text(text, None, font_size as u16, 1.0);

                draw_text(
                    text,
                    screen_width() / 2.0 - text_size.width / 2.0,
                    screen_height() / 2.0,
                    font_size,
                    WHITE,
                );

                if is_key_pressed(KeyCode::R) {
                    snake = vec![
                        SnakeSegment { x: 5, y: 5 },
                        SnakeSegment { x: 4, y: 5 },
                        SnakeSegment { x: 3, y: 5 },
                    ];
                    direction = Direction::Right;
                    state = GameState::Playing;
                }
                if is_key_pressed(KeyCode::Q) {
                    std::process::exit(0);
                }

                next_frame().await
            }
        }
    }
}
