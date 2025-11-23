use color_eyre::eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::{Block, Borders, Paragraph, Widget};
use ratatui::{DefaultTerminal, Frame};

use std::cmp::max;
use std::io::Error as IOError;
use std::path::{Path, PathBuf};
use std::{env, fs};

// Be good to have a cursor, but then we need to think about whether we're doing row / col or
// fileoffset, and where the transition should occur.

struct OpenFile {
    path: Option<PathBuf>,
    lines: Vec<String>,
}
impl OpenFile {
    fn load(path: PathBuf) -> Result<OpenFile, IOError> {
        let content = fs::read_to_string(&path)?;
        let lines: Vec<String> = content.lines().map(String::from).collect();
        Ok(OpenFile {
            path: Some(path),
            lines,
        })
    }
}

#[derive(Clone, Copy)]
struct CursorPos {
    line_no: usize,
    col_no: usize,
}
impl CursorPos {
    pub fn new() -> Self {
        CursorPos {
            line_no: 1,
            col_no: 1,
        }
    }
}

struct FileView<'file> {
    file: &'file OpenFile,
    cursor_pos: CursorPos,
}
impl<'a> Widget for &FileView<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer) {
        let max_line_length = area.width as usize;
        let lines_to_render = &self.file.lines[self.cursor_pos.line_no - 1..]
            .iter()
            .map(|line| &line[0..std::cmp::min(line.len(), max_line_length)]);
        for (i, line) in lines_to_render.clone().enumerate() {
            buf.set_string(area.left(), area.top() + i as u16, line, Style::default());
        }
    }
}

struct AppState {
    open_file: OpenFile,
    cusor_pos: CursorPos,
}
impl AppState {
    fn new(open_file: OpenFile) -> AppState {
        AppState {
            open_file,
            cusor_pos: CursorPos::new(),
        }
    }
    fn cursor_down(&mut self) {
        let max = self.open_file.lines.len();
        if self.cusor_pos.line_no < max {
            self.cusor_pos.line_no += 1;
        }
    }
    fn cursor_up(&mut self) {
        if self.cusor_pos.line_no > 1 {
            self.cusor_pos.line_no -= 1;
        }
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let path = args.get(1).map(Path::new).expect("File path required");
    println!("Opening {path:?}");
    let opened = OpenFile::load(path.to_owned()).expect("Error opening file");
    let app_state = AppState::new(opened);

    let terminal = ratatui::init();
    let result = run(app_state, terminal);
    ratatui::restore();
    result
}

fn run(mut app_state: AppState, mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        terminal.draw(|frame: &mut Frame| render(&app_state, frame))?;
        match event::read()? {
            Event::Key(KeyEvent {
                code: KeyCode::Char(ch),
                ..
            }) => match ch {
                'q' => break Ok(()),
                'j' => app_state.cursor_down(),
                'k' => app_state.cursor_up(),
                _ => {}
            },
            _ => {}
        }
    }
}

fn render(app_state: &AppState, frame: &mut Frame) {
    let file = &app_state.open_file;
    let file_path = if let Some(path_buff) = &file.path {
        path_buff.to_str().unwrap_or("?").to_string()
    } else {
        "<unsaved>".to_owned()
    };

    let block = Block::new().borders(Borders::all()).title(file_path);
    frame.render_widget(&block, frame.area());

    let file_view = FileView {
        file: file,
        cursor_pos: app_state.cusor_pos,
    };
    frame.render_widget(&file_view, block.inner(frame.area()));
}
