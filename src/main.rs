use color_eyre::eyre::Result;
use crossterm::event::{self, Event};
use ratatui::text::Text;
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::{DefaultTerminal, Frame};

use std::io::Error as IOError;
use std::path::{Path, PathBuf};
use std::{env, fs};

struct OpenFile {
    path: PathBuf,
    content: String,
}
impl OpenFile {
    fn load(path: PathBuf) -> Result<OpenFile, IOError> {
        let content = fs::read_to_string(&path)?;
        Ok(OpenFile { path, content })
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let path = args.get(1).map(Path::new).expect("File path required");
    println!("Opening {path:?}");
    let opened = OpenFile::load(path.to_owned()).expect("Error opening file");

    let terminal = ratatui::init();
    let result = run(opened, terminal);
    ratatui::restore();
    result
}

fn run(file: OpenFile, mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        terminal.draw(|frame: &mut Frame| render(&file, frame))?;
        if matches!(event::read()?, Event::Key(_)) {
            break Ok(());
        }
    }
}

fn render(file: &OpenFile, frame: &mut Frame) {
    let file_text = Paragraph::new(file.content.to_string());
    let file_path = file.path.to_str().unwrap_or("?");
    let block = Block::new().borders(Borders::all()).title(file_path);

    frame.render_widget(file_text.block(block), frame.area());
}
