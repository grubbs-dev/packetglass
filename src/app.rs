use crate::{
    capture::{Capability, Collector, Snapshot},
    export::{self, Format},
    state::Observations,
    ui::{self, View},
};
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    io,
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};
use thiserror::Error;
#[derive(Debug, Error)]
pub enum AppError {
    #[error("terminal error: {0}")]
    Io(#[from] io::Error),
}
pub struct App {
    state: Observations,
    selected: Option<String>,
    capability: Capability,
    paused: bool,
    view: View,
    filter: String,
    export_dir: PathBuf,
    receiver: Receiver<Snapshot>,
    last_status: String,
    selected_row: usize,
    refresh: Duration,
}
impl App {
    pub fn new(
        selected: Option<String>,
        refresh: Duration,
        no_capture: bool,
        export_dir: PathBuf,
    ) -> Self {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            loop {
                if let Ok(s) = Collector::collect()
                    && sender.send(s).is_err()
                {
                    break;
                }
                thread::sleep(refresh);
            }
        });
        Self {
            state: Observations::default(),
            selected,
            capability: Capability::detect(no_capture),
            paused: false,
            view: View::Overview,
            filter: String::new(),
            export_dir,
            receiver,
            last_status: "collecting local network metadata".into(),
            selected_row: 0,
            refresh,
        }
    }
    pub fn collect_once(&mut self) -> Result<(), AppError> {
        self.apply_snapshot(Collector::collect()?);
        Ok(())
    }
    pub fn export(&self, format: Format) -> Result<PathBuf, export::ExportError> {
        export::write(&self.export_dir, format, &self.state)
    }
    pub fn run(&mut self) -> Result<(), AppError> {
        let mut session = TerminalSession::start()?;
        loop {
            while let Ok(s) = self.receiver.try_recv() {
                if !self.paused {
                    self.apply_snapshot(s);
                }
            }
            session.terminal.draw(|f| ui::render(f, self))?;
            if event::poll(Duration::from_millis(100))? && self.handle(event::read()?) {
                break;
            }
        }
        Ok(())
    }
    fn apply_snapshot(&mut self, mut snapshot: Snapshot) {
        if let Some(name) = &self.selected {
            snapshot
                .interfaces
                .retain(|interface| interface.name == *name);
        }
        self.state.apply(snapshot);
    }
    fn handle(&mut self, event: Event) -> bool {
        let Event::Key(key) = event else { return false };
        match key.code {
            KeyCode::Char('q') => true,
            KeyCode::Char('?') => {
                self.view = View::Help;
                false
            }
            KeyCode::Char('p') => {
                self.paused = !self.paused;
                self.last_status = if self.paused {
                    "collection paused"
                } else {
                    "collection resumed"
                }
                .into();
                false
            }
            KeyCode::Char('r') => {
                self.state.reset();
                self.last_status = "counters reset".into();
                false
            }
            KeyCode::Char('e') => {
                match self.export(Format::Json) {
                    Ok(p) => self.last_status = format!("exported {}", p.display()),
                    Err(e) => self.last_status = e.to_string(),
                };
                false
            }
            KeyCode::Char('/') => {
                self.filter.clear();
                self.last_status = "filter: type text, type text then Esc to clear".into();
                false
            }
            KeyCode::Char(c @ '1'..='6') => {
                self.view = View::from_number(c);
                self.selected_row = 0;
                false
            }
            KeyCode::Up => {
                self.selected_row = self.selected_row.saturating_sub(1);
                self.last_status = format!("selected row {}", self.selected_row + 1);
                false
            }
            KeyCode::Down => {
                self.selected_row = self.selected_row.saturating_add(1);
                self.last_status = format!("selected row {}", self.selected_row + 1);
                false
            }
            KeyCode::Tab => {
                self.last_status = "focus moved to next panel".into();
                false
            }
            KeyCode::Esc => {
                self.filter.clear();
                if self.view == View::Help {
                    self.view = View::Overview;
                }
                false
            }
            KeyCode::Char(c) if !c.is_control() => {
                self.filter.push(c);
                false
            }
            KeyCode::Backspace => {
                self.filter.pop();
                false
            }
            _ => false,
        }
    }
    pub fn state(&self) -> &Observations {
        &self.state
    }
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }
    pub fn capability(&self) -> &Capability {
        &self.capability
    }
    pub fn paused(&self) -> bool {
        self.paused
    }
    pub fn view(&self) -> View {
        self.view
    }
    pub fn filter(&self) -> &str {
        &self.filter
    }
    pub fn status(&self) -> &str {
        &self.last_status
    }
    pub fn selected_row(&self) -> usize {
        self.selected_row
    }
    pub fn refresh(&self) -> Duration {
        self.refresh
    }
}
struct TerminalSession {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
}
impl TerminalSession {
    fn start() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let terminal = Terminal::new(CrosstermBackend::new(stdout))?;
        Ok(Self { terminal })
    }
}
impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _ = self.terminal.show_cursor();
    }
}
