use asciiturtle::*;

fn main(){
    let mut tina = Turtle::new(0,0,0);      //create 2 turtles, Tina and Tommy, and set their initial color and location
    tina.init();
    tina.goto(10,10);
    tina.changecolor("blue");
    let mut tommy = Turtle::new(0,0,0);
    tommy.init();
    tommy.goto(20,20);
    tommy.changecolor("red");
    tina.pendown();

    loop{
        for _ in 0..4{      //repeat for all sides of drawn square
            tina.forward(1);    //2 squares made by our turtles
            tina.turn(-1);
            tommy.forward(3);
            tommy.turn(1);

            clear_scr();
            gfx(&tina);
            gfx(&tommy);
            delay(250);
        }
        tina.togglepen();       //toggling pen for both turtles after finishing each square, note that Tina's pen is inverted because of the pendown() in the init section
        tommy.togglepen();
    }
}
