mod language;
mod reasons;

use clap::Parser;
use rand::prelude::*;

use language::Language;

#[derive(Parser)]
#[command(name = "no", version, about, long_about = None)]
struct Cli {
    /// Override the system language
    #[arg(short, long, value_enum)]
    lang: Option<Language>,
}

fn main() {
    let cli = Cli::parse();
    let language = cli
        .lang
        .unwrap_or_else(|| Language::from_locales(sys_locale::get_locales()));
    
    let reason = reasons::for_language(language)
        .choose(&mut rand::rng())
        .expect("Each language must have at least one reason");

    println!("{reason}");
}
