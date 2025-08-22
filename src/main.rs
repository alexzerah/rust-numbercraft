use clap::Parser;
use numbercraft::{Game, Verdict};
use std::io::{self, Write};

#[derive(Parser)]
struct Opts {
    #[arg(long, default_value_t = 1)]
    min: u32,
    #[arg(long, default_value_t = 100)]
    max: u32,
    #[arg(long)]
    seed: Option<u64>,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let opts = Opts::parse();
    let mut game = Game::new(opts.min, opts.max, opts.seed);

    println!("Devine le nombre entre {} et {}…", opts.min, opts.max);
    loop {
        print!("→ Ta proposition : ");
        io::stdout().flush()?;
        let mut buf = String::new();
        io::stdin().read_line(&mut buf)?;
        let Ok(n) = buf.trim().parse::<u32>() else {
            println!("Entrée invalide.");
            continue;
        };
        match game.guess(n) {
            Verdict::TooSmall => println!("Trop petit."),
            Verdict::TooBig => println!("Trop grand."),
            Verdict::Equal => {
                println!("Trouvé en {} coups.", game.attempts());
                break;
            }
        }
    }
    Ok(())
}
