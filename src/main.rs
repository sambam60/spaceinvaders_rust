// Space Invaders game in Rust

use std::io::{self, Write};
use std::time::{Duration, Instant};

use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute, terminal,
};

const WIDTH: usize = 40;
const HEIGHT: usize = 20;
const FRAME_TIME: Duration = Duration::from_millis(50);
const ENEMY_STEP_TIME: Duration = Duration::from_millis(400);

type CtResult<T> = io::Result<T>;

struct Game {
    player_x: usize,
    player_y: usize,
    bullets: Vec<Bullet>,
    enemies: Vec<Enemy>,
    enemy_dir: i32,
    last_enemy_step: Instant,
    score: u32,
    victory: bool,
    game_over: bool,
}

struct Bullet {
    x: usize,
    y: usize,
}

struct Enemy {
    x: usize,
    y: usize,
}

impl Game {
    fn new() -> Self {
        let mut enemies = Vec::new();
        for row in 0..3 {
            for col in 0..10 {
                enemies.push(Enemy {
                    x: 3 + col * 3,
                    y: 2 + row * 2,
                });
            }
        }

        Self {
            player_x: WIDTH / 2,
            player_y: HEIGHT - 2,
            bullets: Vec::new(),
            enemies,
            enemy_dir: 1,
            last_enemy_step: Instant::now(),
            score: 0,
            victory: false,
            game_over: false,
        }
    }

    fn move_player(&mut self, delta: i32) {
        let new_x = (self.player_x as i32 + delta).clamp(1, (WIDTH - 2) as i32);
        self.player_x = new_x as usize;
    }

    fn shoot(&mut self) {
        if self.bullets.len() < 5 && self.player_y > 0 {
            self.bullets.push(Bullet {
                x: self.player_x,
                y: self.player_y - 1,
            });
        }
    }

    fn update(&mut self) {
        if self.game_over || self.victory {
            return;
        }

        // Move bullets upward; keep those still inside the play area.
        for bullet in &mut self.bullets {
            if bullet.y > 0 {
                bullet.y -= 1;
            }
        }
        self.bullets.retain(|b| b.y > 0);

        // Move enemies horizontally; when hitting a wall, descend and flip direction.
        if self.last_enemy_step.elapsed() >= ENEMY_STEP_TIME {
            let hit_wall = self.enemies.iter().any(|e| {
                (e.x <= 1 && self.enemy_dir < 0) || (e.x >= WIDTH - 2 && self.enemy_dir > 0)
            });

            if hit_wall {
                for enemy in &mut self.enemies {
                    enemy.y += 1;
                }
                self.enemy_dir *= -1;
            } else {
                for enemy in &mut self.enemies {
                    enemy.x = (enemy.x as i32 + self.enemy_dir) as usize;
                }
            }

            self.last_enemy_step = Instant::now();
        }

        // Bullet/enemy collisions: collect which enemies were hit, then remove.
        let mut hit_enemies: Vec<usize> = Vec::new();
        let mut spent_bullets: Vec<usize> = Vec::new();

        for (bi, bullet) in self.bullets.iter().enumerate() {
            for (ei, enemy) in self.enemies.iter().enumerate() {
                if bullet.x == enemy.x && bullet.y == enemy.y && !hit_enemies.contains(&ei) {
                    hit_enemies.push(ei);
                    spent_bullets.push(bi);
                    break;
                }
            }
        }

        self.score += hit_enemies.len() as u32;

        // Remove in reverse index order to keep indices valid.
        hit_enemies.sort_unstable();
        for &ei in hit_enemies.iter().rev() {
            self.enemies.remove(ei);
        }
        spent_bullets.sort_unstable();
        for &bi in spent_bullets.iter().rev() {
            self.bullets.remove(bi);
        }

        // Defeat: any enemy reached the player's row.
        if self.enemies.iter().any(|e| e.y >= self.player_y) {
            self.game_over = true;
        }

        // Victory: all enemies destroyed.
        if self.enemies.is_empty() {
            self.victory = true;
        }
    }

    fn draw<W: Write>(&self, out: &mut W) -> CtResult<()> {
        execute!(out, cursor::MoveTo(0, 0))?;

        let mut buffer = String::with_capacity((WIDTH + 3) * (HEIGHT + 4));

        // Top border
        buffer.push('+');
        for _ in 0..WIDTH {
            buffer.push('-');
        }
        buffer.push_str("+\r\n");

        for y in 0..HEIGHT {
            buffer.push('|');
            for x in 0..WIDTH {
                let ch = if self.player_x == x && self.player_y == y {
                    'A'
                } else if self.bullets.iter().any(|b| b.x == x && b.y == y) {
                    '|'
                } else if self.enemies.iter().any(|e| e.x == x && e.y == y) {
                    'W'
                } else {
                    ' '
                };
                buffer.push(ch);
            }
            buffer.push_str("|\r\n");
        }

        // Bottom border
        buffer.push('+');
        for _ in 0..WIDTH {
            buffer.push('-');
        }
        buffer.push_str("+\r\n");

        // Status line
        buffer.push_str(&format!(
            " Score: {}  Enemies: {}              \r\n",
            self.score,
            self.enemies.len()
        ));
        buffer.push_str(" Controls: A/Left  D/Right  Space:Shoot  Q:Quit\r\n");

        if self.victory {
            buffer.push_str("\r\n *** You cleared the invaders! Press Q to exit. ***\r\n");
        } else if self.game_over {
            buffer.push_str("\r\n *** Invaders reached you! Press Q to exit. ***\r\n");
        }

        out.write_all(buffer.as_bytes())?;
        out.flush()?;
        Ok(())
    }

    fn is_finished(&self) -> bool {
        self.victory || self.game_over
    }
}

fn main() -> CtResult<()> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(
        stdout,
        terminal::EnterAlternateScreen,
        cursor::Hide,
        terminal::Clear(terminal::ClearType::All)
    )?;

    let mut game = Game::new();
    let mut last_frame = Instant::now();

    loop {
        let timeout = FRAME_TIME.saturating_sub(last_frame.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key_event) = event::read()? {
                match key_event.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Left | KeyCode::Char('a') => game.move_player(-1),
                    KeyCode::Right | KeyCode::Char('d') => game.move_player(1),
                    KeyCode::Char(' ') => game.shoot(),
                    _ => {}
                }
            }
        }

        if last_frame.elapsed() >= FRAME_TIME {
            game.update();
            game.draw(&mut stdout)?;
            last_frame = Instant::now();
        }

        if game.is_finished() {
            game.draw(&mut stdout)?;
        }
    }

    execute!(
        stdout,
        cursor::Show,
        terminal::LeaveAlternateScreen
    )?;
    terminal::disable_raw_mode()?;
    Ok(())
}
