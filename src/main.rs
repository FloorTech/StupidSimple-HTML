use clap::Parser;
use std::io;
mod sshtml;

#[derive(Parser)]
#[command(name = "sshtml")]
#[command(version = "0.1.0")]
#[command(author = "FloorTech")]
#[command(
    about = "Allows users to input StupidSimple HTML, and outputs normal and static HTML that works on most platforms."
)]
struct Cli {
    #[arg(short, long)]
    input: String,

    #[arg(short, long)]
    output: Option<String>,

    #[arg(short, long, default_value_t = false)]
    comments: bool,
}

fn main() -> io::Result<()> {
    let args: Cli = Cli::parse();
    let input_file: String = args.input;

    if !input_file.ends_with(".sshtml") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Input must be a .sshtml file!",
        ));
    }

    let output_file: String = args
        .output
        .clone()
        .unwrap_or_else(|| input_file.replace(".sshtml", ".html"));

    if !output_file.ends_with(".html") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Output must be a .html file!",
        ));
    }

    sshtml::file_readparse(input_file, output_file, args.comments)
}
