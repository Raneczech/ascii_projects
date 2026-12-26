use asciiturtle::*;

fn main(){
    let mut display = [[0;40];40];
    display[20][20] = 2;    //sets the pixel at 20,20 to ##
    clear_scr();
    printgrid(display, "blue");
}
