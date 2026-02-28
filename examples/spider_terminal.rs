use crossterm::{
    execute,
    terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{stdout, Write};
use std::time::{Duration, Instant};

#[derive(Clone)]
struct Position {
    x: f32,
    y: f32,
}

struct SpiderState {
    position: Position,
    leg_angles: Vec<f32>,
    time: f32,
}

fn main() -> std::io::Result<()> {
    let mut stdout = stdout();

    execute!(stdout, EnterAlternateScreen, Clear(ClearType::All))?;

    let mut spider = SpiderState {
        position: Position { x: 40.0, y: 15.0 },
        leg_angles: vec![0.0; 8],
        time: 0.0,
    };

    let start = Instant::now();

    loop {
        let elapsed = start.elapsed().as_secs_f32();
        spider.time = elapsed;

        if elapsed > 30.0 {
            break;
        }

        spider.position.x = 40.0 + (elapsed * 2.0).sin() * 20.0;
        spider.position.y = 15.0 + (elapsed * 1.5).cos() * 5.0;

        for i in 0..8 {
            let phase = if i % 2 == 0 {
                0.0
            } else {
                std::f32::consts::PI
            };
            spider.leg_angles[i] = (elapsed * 3.0 + phase + i as f32 * 0.5).sin() * 0.3;
        }

        execute!(stdout, Clear(ClearType::All))?;

        render_spider(&spider, &mut stdout)?;

        stdout.flush()?;

        std::thread::sleep(Duration::from_millis(100));
    }

    execute!(stdout, LeaveAlternateScreen)?;

    println!("Spider demo completed!");

    Ok(())
}

fn render_spider(spider: &SpiderState, stdout: &mut std::io::Stdout) -> std::io::Result<()> {
    let width = 80;
    let height = 30;

    let mut screen: Vec<Vec<char>> = vec![vec![' '; width]; height];
    let mut colors: Vec<Vec<u8>> = vec![vec![0u8; width]; height];

    let px = spider.position.x as usize;
    let py = spider.position.y as usize;

    if py > 0 && py < height - 1 && px > 0 && px < width - 1 {
        screen[py][px] = '@';
        colors[py][px] = 5;
    }

    render_body(&mut screen, &mut colors, px, py);
    render_legs(&mut screen, &mut colors, px, py, &spider.leg_angles);

    for y in 0..height {
        for x in 0..width {
            let ch = screen[y][x];
            let color = colors[y][x];

            if ch != ' ' {
                let colored = match color {
                    1 => "\x1b[38;2;150;100;180m",
                    2 => "\x1b[38;2;180;140;200m",
                    3 => "\x1b[38;2;120;80;140m",
                    4 => "\x1b[38;2;200;150;100m",
                    5 => "\x1b[38;2;255;200;50m",
                    _ => "\x1b[0m",
                };
                write!(stdout, "{}{}", colored, ch)?;
            } else {
                write!(stdout, " ")?;
            }
        }
        writeln!(stdout)?;
    }

    writeln!(
        stdout,
        "\x1b[0mSpider @ ({:.1}, {:.1}) | Auto-animated for 30 seconds",
        spider.position.x, spider.position.y
    )?;

    Ok(())
}

fn render_body(screen: &mut Vec<Vec<char>>, colors: &mut Vec<Vec<u8>>, px: usize, py: usize) {
    let height = screen.len();
    let width = screen[0].len();

    if py + 2 < height && px - 1 > 0 && px + 1 < width {
        screen[py + 2][px] = '_';
        screen[py + 2][px - 1] = '/';
        screen[py + 2][px + 1] = '\\';
        colors[py + 2][px] = 2;
        colors[py + 2][px - 1] = 2;
        colors[py + 2][px + 1] = 2;
    }

    if py + 1 < height && px - 2 > 0 && px + 2 < width {
        screen[py + 1][px - 2] = '/';
        screen[py + 1][px - 1] = '_';
        screen[py + 1][px] = '_';
        screen[py + 1][px + 1] = '_';
        screen[py + 1][px + 2] = '\\';
        colors[py + 1][px - 2] = 1;
        colors[py + 1][px - 1] = 1;
        colors[py + 1][px] = 1;
        colors[py + 1][px + 1] = 1;
        colors[py + 1][px + 2] = 1;
    }

    if py > 0 && px - 1 > 0 && px + 1 < width {
        screen[py][px - 1] = '/';
        screen[py][px] = 'O';
        screen[py][px + 1] = '\\';
        colors[py][px - 1] = 1;
        colors[py][px] = 3;
        colors[py][px + 1] = 1;
    }

    if py > 0 && px > 0 {
        screen[py - 1][px - 1] = '/';
        screen[py - 1][px] = '\\';
        colors[py - 1][px - 1] = 3;
        colors[py - 1][px] = 3;
    }
}

fn render_legs(
    screen: &mut Vec<Vec<char>>,
    colors: &mut Vec<Vec<u8>>,
    px: usize,
    py: usize,
    angles: &[f32],
) {
    let height = screen.len();
    let width = screen[0].len();

    for (i, &angle) in angles.iter().enumerate() {
        let side = if i % 2 == 0 { -1 } else { 1 };
        let row = i / 2;

        let base_angle = -0.5 + row as f32 * 0.3;
        let total_angle = base_angle + side as f32 * angle;

        let leg_length = 6;

        for j in 1..=leg_length {
            let lx = px as f32 + (j as f32 * total_angle.cos() * side as f32);
            let ly = (py - 1) as f32 - (j as f32 * total_angle.sin());

            let lxi = lx as isize;
            let lyi = ly as isize;

            if lyi >= 0 && lyi < height as isize && lxi >= 0 && lxi < width as isize {
                let lxi = lxi as usize;
                let lyi = lyi as usize;

                let joint_char = if j == leg_length { '*' } else { '-' };
                let joint_color = if j == leg_length { 4 } else { 4 };

                if screen[lyi][lxi] == ' ' {
                    screen[lyi][lxi] = joint_char;
                    colors[lyi][lxi] = joint_color;
                }
            }
        }

        let total_angle2 = total_angle * 1.3;

        for j in 1..=leg_length - 2 {
            let lx = px as f32
                + (leg_length as f32 * total_angle.cos() * side as f32)
                + (j as f32 * total_angle2.cos() * side as f32);
            let ly = (py - 1) as f32
                - (leg_length as f32 * total_angle.sin())
                - (j as f32 * total_angle2.sin());

            let lxi = lx as isize;
            let lyi = ly as isize;

            if lyi >= 0 && lyi < height as isize && lxi >= 0 && lxi < width as isize {
                let lxi = lxi as usize;
                let lyi = lyi as usize;

                let joint_char = if j == leg_length - 3 { '*' } else { '-' };

                if screen[lyi][lxi] == ' ' {
                    screen[lyi][lxi] = joint_char;
                    colors[lyi][lxi] = 4;
                }
            }
        }
    }
}
