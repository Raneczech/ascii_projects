use std::io::{self, Write};
use std::thread::sleep;
use std::time::Duration;

pub const SIZE: usize = 40; // EDIT THIS TO CHANGE THE RESOLUTION



const MAX: isize = (SIZE - 1) as isize;

/*=========turtle's data (turtle.[insert variable name])==========*/
pub struct Turtle {
    x: isize,
    y: isize,
    dir: isize,
    pen: bool,
    map: [[isize; SIZE]; SIZE],
    color: String,
}

impl Turtle {
    /*======DEFINITION========*/
    pub fn new(x: isize, y: isize, dir: isize) -> Self {
        Self { x: x.min(MAX), y: y.min(MAX), dir: dir % 4, pen: false, map: [[0; SIZE]; SIZE], color: String::from("\x1b[37m"),}
    }
    pub fn init(&mut self){
        let x = self.x as isize;
        let y = self.y as isize;
        self.map[x as usize][y as usize]=1;
    }
    /*=========MOVEMENT==========*/
    pub fn goto(&mut self, mut tx: isize, mut ty: isize) {
        let x = self.x as isize;
        let y = self.y as isize;

        tx = tx % (SIZE as isize);
        ty = ty % (SIZE as isize);

        if tx < 0 {
            tx = SIZE as isize;
        }
        if ty < 0 {
            ty = SIZE as isize;
        }

        self.map[x as usize][y as usize]=if self.pen{2}else{0};
        self.x = tx.min(MAX);
        self.y = ty.min(MAX);
        let x = self.x as isize;
        let y = self.y as isize;
        self.map[x as usize][y as usize]=1;
    }

    pub fn turn(&mut self, turn_quarters: isize) {
        self.dir = (self.dir as isize + turn_quarters).rem_euclid(4) as isize;
    }

    pub fn forward(&mut self, distance: isize) {
        let x = self.x as isize;
        let y = self.y as isize;
        self.map[x as usize][y as usize]=if self.pen{2}else{0};
        match self.dir {
            0 => for _ in 0..distance{self.goto(self.x-1,self.y);},
            1 => for _ in 0..distance{self.goto(self.x,self.y+1);},
            2 => for _ in 0..distance{self.goto(self.x+1,self.y);},
            _ => for _ in 0..distance{self.goto(self.x,self.y-1);},
        }
        let x = self.x as isize;
        let y = self.y as isize;
        self.map[x as usize][y as usize] = 1;
    }
    pub fn backward(&mut self, distance: isize) {
        let x = self.x as isize;
        let y = self.y as isize;
        self.map[x as usize][y as usize]=if self.pen{2}else{0};
        match self.dir {
            0 => for _ in 0..distance{self.goto(self.x+1,self.y);},
            1 => for _ in 0..distance{self.goto(self.x,self.y-1);},
            2 => for _ in 0..distance{self.goto(self.x-1,self.y);},
            _ => for _ in 0..distance{self.goto(self.x,self.y+1);},
        }
        let x = self.x as isize;
        let y = self.y as isize;
        self.map[x as usize][y as usize] = 1;
    }
    /*============3 MOST IMPORTANT VARIABLES==========*/
    pub fn x(&mut self) -> isize{
        return self.x as isize;
    }
    pub fn y(&mut self) -> isize{
        return self.y as isize;
    }
    pub fn map(&mut self) -> [[isize; SIZE];SIZE]{
        return self.map;
    }

    /*=============PEN AND ERASER MANIPULATION==============*/
    pub fn penup(&mut self){
        self.pen = false;
    }
    pub fn pendown(&mut self){
        self.pen = true;
    }
    pub fn togglepen(&mut self){
        self.pen = !self.pen;
    }
    pub fn changecolor(&mut self, color: &str) {
        self.color = color.to_string();
    }
}

/*==============USEFUL STUFF=============*/
pub fn delay(millis: u64){
    sleep(Duration::from_millis(millis));
}

pub fn clear_scr() {
    print!("\x1b[2J");          // zavolej jen jednou na začátku
}

pub fn colortoesc(col: &str) -> &str{
    let mut color = col;
    match color {
        "black"   => color = "\x1b[30m",
        "red"     => color = "\x1b[31m",
        "green"   => color = "\x1b[32m",
        "yellow"  => color = "\x1b[33m",
        "blue"    => color = "\x1b[34m",
        "magenta" => color = "\x1b[35m",
        "cyan"    => color = "\x1b[36m",
        "white"   => color = "\x1b[37m",
        _ => return "",
    }
    color
}

pub fn gfx(turtle: &Turtle) {
    let grid = &turtle.map;
    let color: &str = &turtle.color;
    printgrid(*grid, color);
}


pub fn printgrid(grid: [[isize;SIZE];SIZE], mut color: &str) {
    let coltmp = color;
    color = colortoesc(&coltmp);
    print!("{color}");
    let mut frame = String::from("\x1b[H");   // skok do rohu
    for row in grid {
        for cell in row {
            frame.push_str(match cell {
                0 => "\x1b[2C",
                1 => "@@",
                _ => "##",
            });
        }
        frame.push('\n');
    }
    print!("{frame}");
    io::stdout().flush().unwrap();
}

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

pub fn getch() -> io::Result<char> {
    enable_raw_mode()?;
    let c = loop {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                if let KeyCode::Char(c) = key.code {
                    break c;
                }
            }
        }
    };
    disable_raw_mode()?;
    Ok(c)
}
