use asciiturtle::*;

fn main() -> Result<(), Box<dyn std::error::Error>>{    //result needed for raw mode
    let mut tina = Turtle::new(20,20,0);
    tina.init();
    loop{
        let c: char = getch()?;     //reading raw key events
        match c{
            'w'|'W' => tina.forward(1),
            's'|'S' => tina.backward(1),
            'a'|'A' => tina.turn(-1),
            'd'|'D' => tina.turn(1),
            'q' => return Ok(()),
            _ => continue,
        }
        clear_scr();
        gfx(&tina);
    }
    Ok(())  //exit code 0 (better to add to the end of the main() function, even if the code doesn't go here
}
