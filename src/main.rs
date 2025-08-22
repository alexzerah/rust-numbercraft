use clap::Parser;
use numbercraft::{Game, Verdict};
use owo_colors::OwoColorize;
use std::io::{self, IsTerminal, Write};

/// Jeu de devinette d'entier (CLI colorée/ergonomique).
#[derive(Parser, Debug)]
#[command(name = "numbercraft", version, about)]
struct Opts {
    /// Borne minimale (incluse)
    #[arg(long, default_value_t = 1)]
    min: u32,
    /// Borne maximale (incluse)
    #[arg(long, default_value_t = 100)]
    max: u32,
    /// Graine optionnelle (reproductibilité)
    #[arg(long)]
    seed: Option<u64>,
    /// Désactiver les couleurs (utile en CI)
    #[arg(long, default_value_t = false)]
    no_color: bool,
    /// Désactiver les emoji (environnements stricts)
    #[arg(long, default_value_t = false)]
    no_emoji: bool,
}

fn main() {
    let mut opts = Opts::parse();

    // Couleurs activées seulement si TTY + pas d’override --no-color
    let colors = std::io::stdout().is_terminal() && !opts.no_color;

    // Emoji
    let ic_target = if opts.no_emoji { "" } else { "🎯 " };
    let ic_arrow = if opts.no_emoji { ">" } else { "➤" };
    let ic_ok = if opts.no_emoji { "OK" } else { "✔" };
    let ic_err = if opts.no_emoji { "ERR" } else { "✖" };
    let ic_win = if opts.no_emoji {
        "Bravo"
    } else {
        "🏁 Bravo !"
    };

    if opts.min >= opts.max {
        if colors {
            eprintln!(
                "{}",
                "Erreur : --min doit être strictement inférieur à --max."
                    .red()
                    .bold()
            );
        } else {
            eprintln!("Erreur : --min doit être strictement inférieur à --max.");
        }
        std::process::exit(2);
    }

    let mut game = Game::new(opts.min, opts.max, opts.seed);

    let min_s = if colors {
        format!("{}", opts.min.to_string().cyan().bold())
    } else {
        opts.min.to_string()
    };
    let max_s = if colors {
        format!("{}", opts.max.to_string().cyan().bold())
    } else {
        opts.max.to_string()
    };

    println!(
        "{}{} {} {} {}",
        ic_target,
        "Devine le nombre entre".bold_if(colors),
        min_s,
        "et".dimmed_if(colors),
        max_s
    );
    println!("{}", "Tape un entier et valide.".dimmed_if(colors));

    loop {
        let prompt = if colors {
            format!("{}", format!("{ic_arrow} Proposition : ").bold())
        } else {
            format!("{ic_arrow} Proposition : ")
        };
        print!("{prompt}");
        let _ = io::stdout().flush();

        let mut buf = String::new();
        if io::stdin().read_line(&mut buf).is_err() {
            if colors {
                eprintln!("{}", "Erreur de lecture. Réessaie.".red());
            } else {
                eprintln!("Erreur de lecture. Réessaie.");
            }
            continue;
        }

        let n: u32 = match buf.trim().parse() {
            Ok(v) if (opts.min..=opts.max).contains(&v) => {
                let v_s = if colors {
                    format!("{}", v.to_string().yellow().bold())
                } else {
                    v.to_string()
                };
                println!(
                    "{} {}",
                    ic_ok.green_if(colors),
                    format!("Tu proposes {v_s}")
                );
                v
            }
            _ => {
                let msg = format!(
                    "Entrée invalide — saisis un entier dans [{}, {}].",
                    min_s, max_s
                );
                if colors {
                    println!("{} {}", ic_err.red_if(colors), msg);
                } else {
                    println!("{} {}", ic_err, msg);
                }
                continue;
            }
        };

        match game.guess(n) {
            Verdict::TooSmall => {
                let s = "Trop petit.";
                println!(
                    "{}",
                    if colors {
                        s.blue().bold().to_string()
                    } else {
                        s.to_string()
                    }
                );
            }
            Verdict::TooBig => {
                let s = "Trop grand.";
                println!(
                    "{}",
                    if colors {
                        s.magenta().bold().to_string()
                    } else {
                        s.to_string()
                    }
                );
            }
            Verdict::Equal => {
                let s = format!("Trouvé en {} coups.", game.attempts());
                if colors {
                    println!("{} {}", ic_win.green().bold(), s.bold());
                } else {
                    println!("{} {}", ic_win, s);
                }
                break;
            }
        }
    }
}

/// Extensions minimalistes pour activer/désactiver le style proprement.
trait StyleOpt {
    fn bold_if(self, on: bool) -> String;
    fn dimmed_if(self, on: bool) -> String;
    fn red_if(self, on: bool) -> String;
    fn green_if(self, on: bool) -> String;
}

impl<T: ToString> StyleOpt for T {
    fn bold_if(self, on: bool) -> String {
        let s = self.to_string();
        if on { format!("{}", s.bold()) } else { s }
    }
    fn dimmed_if(self, on: bool) -> String {
        let s = self.to_string();
        if on { format!("{}", s.dimmed()) } else { s }
    }
    fn red_if(self, on: bool) -> String {
        let s = self.to_string();
        if on { format!("{}", s.red()) } else { s }
    }
    fn green_if(self, on: bool) -> String {
        let s = self.to_string();
        if on { format!("{}", s.green()) } else { s }
    }
}
