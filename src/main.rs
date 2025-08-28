use colored::Colorize;
use qr2term;
use qr2term::generate_qr_string;
use qrcode::QrCode;

use crossterm::{
    execute,
    style::{Color, SetBackgroundColor},
    terminal::{Clear, ClearType},
};
use crossterm::terminal::size;

use std::io::{stdout, Stdout, Write};
use std::ptr::{null, null_mut};
use crossterm::style::Stylize;

fn setBackgroundColorTerm(mut stdout:&Stdout, color: Color) {
    execute!(stdout, SetBackgroundColor(color)).unwrap();
}

fn clearBackground(mut stdout:&Stdout) {
    execute!(stdout, Clear(ClearType::All)).unwrap();
}

fn main() {
    let mut stdout = stdout();
    let (cols, rows) = size().unwrap();

    let vertical_padding = (rows as usize).saturating_sub(13) / 2;
    let horizontal_padding = (rows as usize).saturating_sub(25) / 2;



    let tux_ascii = r#"
    .--.
   |o_o |
   |:_/ |
  //   \ \
 (|     | )
/'\_   _/`\
\___)=(___/"#;





    let emptySpaces = r#"




    "#;

    let emptySpace = r#"

    "#;

    let kernelPanicString = "                                                                       KERNEL PANIC!                                                                                                                                                                                                                                      ";

    let rebootString = "                                                           Please reboot your computer.";

    let causeString = "                                               UFS: Unable to mount root fs on unknown-block(0,0)";


    let qrString = generate_qr_string("archlinux.org");

    let binding = qrString.unwrap();
    let binding = binding.trim_start().trim_end();
    let qr_lines: Vec<&str> = binding.lines().collect();

    let qr_height = qr_lines.len();
    let qr_width = qr_lines.iter().map(|l| l.len()).max().unwrap_or(0);



    print!("{}", tux_ascii.to_string().on_dark_blue());
    println!("{}", emptySpace.to_string().on_dark_blue());

    let total_width = cols as usize;
    for line in qr_lines {
        // build a full-width line with left + qr + right
        let left = " ".repeat(horizontal_padding + 55);
        let right = " ".repeat(67);

        // color everything blue, QR part stays its color if needed
        println!("{}{}{}", left.on_dark_blue(), line.on_dark_blue(), right.on_dark_blue());
    }
    println!("{}", " ".repeat(total_width).on_dark_blue());
    println!("{}", " ".repeat(total_width).on_dark_blue());
    print!("{}", kernelPanicString.to_string().on_dark_blue());
    print!("{}", emptySpace.to_string().on_dark_blue());
    print!("{}", rebootString.to_string().on_dark_blue());
    print!("{}", emptySpace.to_string().on_dark_blue());
    println!("{}", causeString.to_string().on_dark_blue());

    setBackgroundColorTerm(&stdout, Color::DarkBlue);
    clearBackground(&stdout);

    std::thread::sleep(std::time::Duration::from_secs(5));


}
