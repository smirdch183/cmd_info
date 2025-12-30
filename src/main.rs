use std::process::Command;
// use std::io::{self, Write};
use colored::*;
use figlet_rs::FIGfont;
use dialoguer::Select;

fn logo(name: &str, version: &str){
    let gap = 1;
    let font = FIGfont::standard().expect("Ошибка загрузки шрифта библеотеки figlet");
    let figure = font.convert(name).expect("Ошибка конвертации текста в ASCII-арт");
    let ascii = figure.to_string();
    let lines: Vec<&str> = ascii.lines().collect();
    let ascii_width = lines.iter().map(|l| l.len()).max().unwrap_or(0);
    let version_line = lines.len() - 2;
    for (i, line) in lines.iter().enumerate() {
        if i == version_line {
            println!(
                "{:<width$}{} Version: {}",
                line.green(),
                " ".repeat(gap),
                version.white().bold(),
                width = ascii_width
            );
        } else {
            println!("{}", line.green());
        }
    }
}

fn info(name: &str, author: &str, github: &str, email: &str) {
    let lines = vec![
        "Project Name : ".to_owned()+ name,
        "Author       : ".to_owned()+ author,
        "Github       : ".to_owned()+ github,
        "Email        : ".to_owned()+ email,
    ];

    let width = lines.iter().map(|l| l.len()).max().unwrap_or(0) + 4;

   println!("{}", format!("┌{}┐", "─".repeat(width)).yellow());

    for line in lines {
        println!(
            "{}  {:<width$}{}",
            "│".yellow(),
            line.yellow(),
            "│".yellow(),
            width = width - 2
        );
    }

    println!("{}", format!("└{}┘", "─".repeat(width)).yellow());
}

// fn menu_header(header: &str) {
//     println!(
//         "\n{} {}\n",
//         "▶".cyan(),
//         header.bright_cyan().bold()
//     );
// }

// fn menu() {
//     let options = vec![
//         "Single Music Mp3 🎵",
//         "Single Video (detailed quality & size but slow fetch)",
//         "Multiple videos 🎥",
//         "Multiple audios 🎶",
//         "Exit YTConverter",
//     ];

//     for (i, opt) in options.iter().enumerate() {
//         println!(
//             "{} {}. {}",
//             "▸".white(),
//             (i + 1).to_string().cyan(),
//             opt
//         );
//     }
// }

fn menu(number: u8) -> usize {
    let menu = match number {
        0 => vec![
            "Магазин",
            "Микротик",
            "Принтер",
            "Выйти из аккаунта",
            "Выход",
            ],

        _ => vec![],
    };
    let cyan = "▶".cyan();
    let action = "Выберите действие".bright_cyan().bold();
    let with = format!("\n{} {}", cyan, action);
    let main_selection = Select::new()
        .with_prompt(with)
        .items(&menu)
        .default(0)
        .interact()
        .unwrap();
    main_selection
}

// fn read_choice() -> String {
//     print!("\n{} ", "➤".cyan());
//     io::stdout().flush().unwrap();
//     let mut input = String::new();
//     io::stdin().read_line(&mut input).unwrap();
//     input.trim().to_string()
// }

fn clear() {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(&["/C", "cls"]).status();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = Command::new("clear").status();
    }
}

// fn text(text: &str, fonts: &str, color: &str, version: &str) {
//     match fonts {
//         "Logo" => {
//             let gap = 1;
//             let font = FIGfont::standard().expect("Ошибка загрузки шрифта библеотеки figlet");
//             let figure = font.convert(text).expect("Ошибка конвертации текста в ASCII-арт");
//             let ascii = figure.to_string();
//             let lines: Vec<&str> = ascii.lines().collect();
//             let ascii_width = lines.iter().map(|l| l.len()).max().unwrap_or(0);
//             let version_line = lines.len() - 2;
//             match color {
//             "Green" => for (i, line) in lines.iter().enumerate() {
//                 if i == version_line {
//                     println!(
//                         "{:<width$}{} Version: {}",
//                         line.green(),
//                         " ".repeat(gap),
//                         version.white().bold(),
//                         width = ascii_width
//                     );
//                 } else {
//                     println!("{}", line.green());
//                 }
//             },
//             _ => {println!("Ошибка");
//                 process::exit(0)}
//             }
//         }
//         _ => {println!("Ошибка");
//                 process::exit(0)}
//     }
// }

fn main() {
    // text("Cmd Info", "Logo", "Green", "0.0.1");
    clear();
    let name = "Info";
    let version = env!("CARGO_PKG_VERSION");
    logo(name, version);
    info(name, "Smirdch", "https://github.com/smirdch183", "@mail.ru");
    let main_selection = menu(0);
    match main_selection {
        0 => println!("Магазин selected"),
        1 => println!("Микротик selected"),
        2 => println!("Принтер selected"),
        3 => println!("Выйти из аккаунта selected"),
        4 => println!("Выход selected"),
        _ => println!("Invalid option"),
    }
    // menu_header("Выберите действие");
    // menu();

    // let choice = read_choice();

    // match choice.as_str() {
    //     "1" => println!("Mp3 selected"),
    //     "2" => println!("Single video selected"),
    //     "3" => println!("Multiple videos selected"),
    //     "4" => println!("Multiple audios selected"),
    //     "5" => println!("Bye 👋"),
    //     _ => println!("Invalid option"),
    // }
}
