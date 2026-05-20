use macroquad::prelude::*;
use std::fs;
struct Player { x: f32, y: f32, speed: f32 }
struct Bullet { x: f32, y: f32 }
struct Enemy { x: f32, y: f32, kind: EnemyKind, health: i32 }
struct Explosion { x: f32, y: f32, timer: i32, max_timer: i32, color: Color }
#[derive(PartialEq, Clone)]
enum EnemyKind { Normal, Fast, Tank }
struct PowerUp { x: f32, y: f32, kind: PowerUpKind }
#[derive(PartialEq)]
enum PowerUpKind { SpeedBoost, RapidFire }
enum GameState { StartScreen, Playing, GameOver }
fn load_high_score() -> u32 {
    match fs::read_to_string("highscore.txt") {
        Ok(c) => c.trim().parse().unwrap_or(0), Err(_) => 0,
    }
}
fn save_high_score(score: u32) { fs::write("highscore.txt", score.to_string()).ok(); }
fn reset_game(p: &mut Player, b: &mut Vec<Bullet>, e: &mut Vec<Enemy>, pu: &mut Vec<PowerUp>, ex: &mut Vec<Explosion>, score: &mut u32, st: &mut i32, lives: &mut i32, inv: &mut i32, espd: &mut f32, si: &mut i32, lv: &mut i32, lt: &mut i32, spt: &mut i32, rt: &mut i32, sc: &mut i32, pst: &mut i32) {
    p.x = screen_width()/2.0; p.y = screen_height()/2.0; p.speed = 5.0;
    b.clear(); e.clear(); pu.clear(); ex.clear();
    *score=0; *st=0; *lives=3; *inv=0; *espd=2.0; *si=60; *lv=1; *lt=0; *spt=0; *rt=0; *sc=0; *pst=0;
}
fn window_conf() -> Conf {
    Conf {
        window_title: "Top-Down Shooter".to_string(),
        window_width: 800,
        window_height: 600,
        ..Default::default()
    }
}
#[macroquad::main(window_conf)]
async fn main() {
    let mut player = Player { x: screen_width()/2.0, y: screen_height()/2.0, speed: 5.0 };
    let mut bullets: Vec<Bullet> = Vec::new();
    let mut enemies: Vec<Enemy> = Vec::new();
    let mut powerups: Vec<PowerUp> = Vec::new();
    let mut explosions: Vec<Explosion> = Vec::new();
    let mut score: u32 = 0;
    let mut spawn_timer: i32 = 0;
    let mut lives: i32 = 3;
    let mut invincible_timer: i32 = 0;
    let mut high_score = load_high_score();
    let mut enemy_speed: f32 = 2.0;
    let mut spawn_interval: i32 = 60;
    let mut level: i32 = 1;
    let mut level_timer: i32 = 0;
    let mut state = GameState::StartScreen;
    let mut blink_timer: i32 = 0;
    let mut speed_timer: i32 = 0;
    let mut rapid_timer: i32 = 0;
    let mut shoot_cooldown: i32 = 0;
    let mut powerup_spawn_timer: i32 = 0;
    loop {
        clear_background(BLACK);
        match state {
            GameState::StartScreen => {
                blink_timer += 1;
                draw_text("TOP-DOWN SHOOTER", screen_width()/2.0-200.0, screen_height()/2.0-120.0, 50.0, GREEN);
                draw_text("WASD - Move  |  SPACE - Shoot", screen_width()/2.0-170.0, screen_height()/2.0-50.0, 24.0, GRAY);
                draw_circle(screen_width()/2.0-100.0, screen_height()/2.0, 10.0, RED);
                draw_text("Normal (1 hit)", screen_width()/2.0-80.0, screen_height()/2.0+7.0, 22.0, RED);
                draw_circle(screen_width()/2.0-100.0, screen_height()/2.0+35.0, 7.0, ORANGE);
                draw_text("Fast (1 hit)", screen_width()/2.0-80.0, screen_height()/2.0+42.0, 22.0, ORANGE);
                draw_circle(screen_width()/2.0-100.0, screen_height()/2.0+70.0, 15.0, DARKBROWN);
                draw_text("Tank (3 hits)", screen_width()/2.0-80.0, screen_height()/2.0+77.0, 22.0, DARKBROWN);
                draw_text("BLUE=Speed  PURPLE=Rapid Fire", screen_width()/2.0-170.0, screen_height()/2.0+115.0, 22.0, GRAY);
                draw_text(&format!("Best: {}", high_score), screen_width()/2.0-80.0, screen_height()/2.0+150.0, 26.0, YELLOW);
                if blink_timer % 60 < 40 { draw_text("Press ENTER to Play!", screen_width()/2.0-140.0, screen_height()/2.0+195.0, 32.0, SKYBLUE); }
                if is_key_pressed(KeyCode::Enter) {
                    reset_game(&mut player,&mut bullets,&mut enemies,&mut powerups,&mut explosions,&mut score,&mut spawn_timer,&mut lives,&mut invincible_timer,&mut enemy_speed,&mut spawn_interval,&mut level,&mut level_timer,&mut speed_timer,&mut rapid_timer,&mut shoot_cooldown,&mut powerup_spawn_timer);
                    state = GameState::Playing;
                }
            }
            GameState::Playing => {
                level_timer += 1;
                if level_timer > 600 { level+=1; level_timer=0; enemy_speed+=0.5; if spawn_interval>20 { spawn_interval-=5; } }
                if speed_timer > 0 { speed_timer-=1; player.speed=9.0; } else { player.speed=5.0; }
                if rapid_timer > 0 { rapid_timer-=1; }
                if shoot_cooldown > 0 { shoot_cooldown-=1; }
                if is_key_down(KeyCode::W) { player.y -= player.speed; }
                if is_key_down(KeyCode::S) { player.y += player.speed; }
                if is_key_down(KeyCode::A) { player.x -= player.speed; }
                if is_key_down(KeyCode::D) { player.x += player.speed; }
                player.x = player.x.clamp(10.0, screen_width()-10.0);
                player.y = player.y.clamp(10.0, screen_height()-10.0);
                let fire_rate = if rapid_timer > 0 { 5 } else { 15 };
                if is_key_down(KeyCode::Space) && shoot_cooldown == 0 {
                    bullets.push(Bullet { x: player.x, y: player.y });
                    shoot_cooldown = fire_rate;
                }
                for bullet in &mut bullets { bullet.y -= 10.0; }
                bullets.retain(|b| b.y > 0.0);
                spawn_timer += 1;
                if spawn_timer > spawn_interval {
                    let roll = rand::gen_range(0, 10);
                    let kind = if level>=3 && roll<2 { EnemyKind::Tank } else if level>=2 && roll<5 { EnemyKind::Fast } else { EnemyKind::Normal };
                    let health = match kind { EnemyKind::Tank => 3, _ => 1 };
                    enemies.push(Enemy { x: rand::gen_range(0.0, screen_width()), y: 0.0, kind, health });
                    spawn_timer = 0;
                }
                for enemy in &mut enemies {
                    let spd = match enemy.kind { EnemyKind::Fast => enemy_speed*2.0, EnemyKind::Tank => enemy_speed*0.6, EnemyKind::Normal => enemy_speed };
                    enemy.y += spd;
                }
                enemies.retain(|e| e.y < screen_height()+40.0);
                powerup_spawn_timer += 1;
                if powerup_spawn_timer > 900 {
                    let kind = if rand::gen_range(0,2)==0 { PowerUpKind::SpeedBoost } else { PowerUpKind::RapidFire };
                    powerups.push(PowerUp { x: rand::gen_range(30.0, screen_width()-30.0), y: rand::gen_range(30.0, screen_height()-30.0), kind });
                    powerup_spawn_timer = 0;
                }
                let mut hits: Vec<(usize,usize)> = vec![];
                for (bi, bullet) in bullets.iter().enumerate() {
                    for (ei, enemy) in enemies.iter().enumerate() {
                        let r = match enemy.kind { EnemyKind::Tank=>15.0, EnemyKind::Fast=>7.0, EnemyKind::Normal=>10.0 };
                        let dx = bullet.x-enemy.x; let dy = bullet.y-enemy.y;
                        if (dx*dx+dy*dy).sqrt() < r+4.0 { hits.push((bi,ei)); }
                    }
                }
                let mut btr: Vec<usize> = vec![];
                let mut etr: Vec<usize> = vec![];
                for (bi,ei) in hits {
                    if etr.contains(&ei) || btr.contains(&bi) { continue; }
                    btr.push(bi); enemies[ei].health -= 1;
                    if enemies[ei].health <= 0 {
                        etr.push(ei);
                        score += match enemies[ei].kind { EnemyKind::Tank=>30, EnemyKind::Fast=>15, EnemyKind::Normal=>10 };
                        let ec = match enemies[ei].kind { EnemyKind::Tank=>DARKBROWN, EnemyKind::Fast=>ORANGE, EnemyKind::Normal=>RED };
                        explosions.push(Explosion { x: enemies[ei].x, y: enemies[ei].y, timer: 20, max_timer: 20, color: ec });
                    }
                }
                btr.sort_unstable(); btr.dedup(); for &i in btr.iter().rev() { if i<bullets.len() { bullets.remove(i); } }
                etr.sort_unstable(); etr.dedup(); for &i in etr.iter().rev() { if i<enemies.len() { enemies.remove(i); } }
                if invincible_timer == 0 {
                    let mut hit = false;
                    for enemy in &enemies {
                        let r = match enemy.kind { EnemyKind::Tank=>15.0, EnemyKind::Fast=>7.0, EnemyKind::Normal=>10.0 };
                        let dx = player.x-enemy.x; let dy = player.y-enemy.y;
                        if (dx*dx+dy*dy).sqrt() < r+10.0 { hit=true; break; }
                    }
                    if hit {
                        lives -= 1; invincible_timer = 120;
                        explosions.push(Explosion { x: player.x, y: player.y, timer: 30, max_timer: 30, color: YELLOW });
                        if lives <= 0 { if score>high_score { high_score=score; save_high_score(high_score); } state=GameState::GameOver; }
                    }
                } else { invincible_timer -= 1; }
                powerups.retain(|pu| {
                    let dx = player.x-pu.x; let dy = player.y-pu.y;
                    if (dx*dx+dy*dy).sqrt() < 20.0 { match pu.kind { PowerUpKind::SpeedBoost=>speed_timer=300, PowerUpKind::RapidFire=>rapid_timer=300 } false } else { true }
                });
                for exp in &mut explosions { exp.timer -= 1; }
                explosions.retain(|e| e.timer > 0);
                for pu in &powerups {
                    let c = match pu.kind { PowerUpKind::SpeedBoost=>BLUE, PowerUpKind::RapidFire=>PURPLE };
                    draw_circle(pu.x, pu.y, 10.0, c); draw_circle_lines(pu.x, pu.y, 13.0, 1.5, WHITE);
                }
                for exp in &explosions {
                    let frac = exp.timer as f32/exp.max_timer as f32;
                    draw_circle(exp.x, exp.y, (1.0-frac)*30.0+5.0, Color::new(exp.color.r, exp.color.g, exp.color.b, frac));
                }
                for enemy in &enemies {
                    match enemy.kind {
                        EnemyKind::Normal => draw_circle(enemy.x, enemy.y, 10.0, RED),
                        EnemyKind::Fast => draw_circle(enemy.x, enemy.y, 7.0, ORANGE),
                        EnemyKind::Tank => {
                            draw_circle(enemy.x, enemy.y, 15.0, DARKBROWN);
                            let f = (enemy.health as f32/3.0)*30.0;
                            draw_rectangle(enemy.x-15.0, enemy.y-22.0, 30.0, 5.0, DARKGRAY);
                            draw_rectangle(enemy.x-15.0, enemy.y-22.0, f, 5.0, GREEN);
                        }
                    }
                }
                for bullet in &bullets { draw_circle(bullet.x, bullet.y, 4.0, YELLOW); }
                let pc = if invincible_timer>0 && (invincible_timer/6)%2==0 { Color::new(1.0,1.0,1.0,0.3) } else { WHITE };
                draw_triangle(Vec2::new(player.x, player.y-12.0), Vec2::new(player.x-9.0, player.y+9.0), Vec2::new(player.x+9.0, player.y+9.0), pc);
                draw_text(&format!("Score: {}", score), 10.0, 28.0, 28.0, WHITE);
                draw_text(&format!("Best: {}", high_score), 10.0, 56.0, 22.0, YELLOW);
                draw_text(&format!("Level: {}", level), screen_width()/2.0-40.0, 28.0, 28.0, SKYBLUE);
                for i in 0..lives { draw_triangle(Vec2::new(screen_width()-20.0-i as f32*25.0, screen_height()-22.0), Vec2::new(screen_width()-29.0-i as f32*25.0, screen_height()-8.0), Vec2::new(screen_width()-11.0-i as f32*25.0, screen_height()-8.0), GREEN); }
                if speed_timer>0 { draw_text(&format!("SPEED {}s", speed_timer/60+1), 10.0, screen_height()-30.0, 22.0, BLUE); }
                if rapid_timer>0 { draw_text(&format!("RAPID {}s", rapid_timer/60+1), 10.0, screen_height()-8.0, 22.0, PURPLE); }
            }
            GameState::GameOver => {
                blink_timer += 1;
                draw_text("GAME OVER", screen_width()/2.0-140.0, screen_height()/2.0-80.0, 60.0, RED);
                draw_text(&format!("Score: {}", score), screen_width()/2.0-70.0, screen_height()/2.0, 36.0, WHITE);
                draw_text(&format!("Best:  {}", high_score), screen_width()/2.0-70.0, screen_height()/2.0+45.0, 36.0, YELLOW);
                if score>=high_score && score>0 { draw_text("NEW HIGH SCORE!", screen_width()/2.0-130.0, screen_height()/2.0+90.0, 30.0, GOLD); }
                if blink_timer%60<40 { draw_text("Press ENTER to Play Again", screen_width()/2.0-175.0, screen_height()/2.0+140.0, 30.0, SKYBLUE); }
                if is_key_pressed(KeyCode::Enter) {
                    reset_game(&mut player,&mut bullets,&mut enemies,&mut powerups,&mut explosions,&mut score,&mut spawn_timer,&mut lives,&mut invincible_timer,&mut enemy_speed,&mut spawn_interval,&mut level,&mut level_timer,&mut speed_timer,&mut rapid_timer,&mut shoot_cooldown,&mut powerup_spawn_timer);
                    state = GameState::Playing;
                }
            }
        }
        next_frame().await;
    }
}
