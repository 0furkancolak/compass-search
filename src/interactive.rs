//! A screen that searches while the user types.

use std::error::Error;
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, Scope};
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, Event};

use crate::cli::Args;
use crate::matches::Matcher;
use crate::output;
use crate::render::Color;
use crate::search;
use crate::walk;
use app::{Action, App, Hit};
use live::{Tickets, Update};
use screen::Screen;

mod app;
mod editor;
mod fragment;
mod live;
mod screen;
mod view;

/// How long to wait for the next key before new results are looked at.
const TICK: Duration = Duration::from_millis(40);
/// The search starts when the user has not typed for this long.
const TYPING_PAUSE: Duration = Duration::from_millis(100);

pub fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("--interactive needs a terminal for input and output".into());
    }
    if args.paths.iter().any(|path| walk::is_standard_input(path)) {
        return Err("--interactive cannot search standard input".into());
    }
    let color = args.color(output::stdout_destination());
    let mut screen = Screen::open()?;
    let result = thread::scope(|scope| {
        let mut session = Session::new(scope, args, color);
        let result = session.run(&mut screen);
        session.cancel();
        result
    });
    let closed = screen.close();
    result?;
    Ok(closed?)
}

/// The app together with the threads that work for it.
struct Session<'scope, 'env> {
    scope: &'scope Scope<'scope, 'env>,
    args: &'env Args,
    color: Color,
    app: App,
    /// When to start a search for the changed query.
    search_due: Option<Instant>,
    matcher: Option<Arc<Matcher>>,
    searches: Tickets,
    /// The hit whose preview was requested last.
    previewed: Option<(PathBuf, usize)>,
    previews: Tickets,
    sender: Sender<Update>,
    updates: Receiver<Update>,
}

impl<'scope, 'env> Session<'scope, 'env> {
    fn new(scope: &'scope Scope<'scope, 'env>, args: &'env Args, color: Color) -> Self {
        let (sender, updates) = mpsc::channel();
        Self {
            scope,
            args,
            color,
            app: App::new(args.patterns.first().map_or("", String::as_str), args.order()),
            search_due: Some(Instant::now()),
            matcher: None,
            searches: Tickets::default(),
            previewed: None,
            previews: Tickets::default(),
            sender,
            updates,
        }
    }

    fn run(&mut self, screen: &mut Screen) -> Result<(), Box<dyn Error>> {
        let mut needs_drawing = true;
        loop {
            needs_drawing |= self.receive_updates();
            needs_drawing |= self.start_due_search();
            self.request_preview();
            if needs_drawing {
                screen.draw(|frame| view::draw(frame, &self.app, self.color))?;
            }
            needs_drawing = event::poll(TICK)?;
            if needs_drawing {
                match self.handle(event::read()?) {
                    Action::None => {}
                    Action::Search => self.schedule_search(),
                    Action::Open(hit) => self.open(&hit, screen)?,
                    Action::Quit => return Ok(()),
                }
            }
        }
    }

    fn handle(&mut self, event: Event) -> Action {
        match event {
            Event::Key(key) if !key.is_release() => self.app.press(key),
            Event::Paste(text) => self.app.paste(&text),
            _ => Action::None,
        }
    }

    fn cancel(&mut self) {
        self.searches.cancel();
        self.previews.cancel();
    }

    fn schedule_search(&mut self) {
        self.searches.cancel();
        self.search_due = Some(Instant::now() + TYPING_PAUSE);
    }

    /// Returns whether anything changed.
    fn start_due_search(&mut self) -> bool {
        if self.search_due.take_if(|due| *due <= Instant::now()).is_none() {
            return false;
        }
        self.previewed = None;
        if self.app.query().is_empty() {
            self.app.clear_results(None);
            return true;
        }
        match search::matcher(self.args, &[self.app.query().to_owned()]) {
            Ok(matcher) => {
                let matcher = Arc::new(matcher);
                self.matcher = Some(Arc::clone(&matcher));
                self.app.begin_search();
                let ticket = self.searches.next();
                let (args, sender) = (self.args, self.sender.clone());
                self.scope.spawn(move || live::search(args, &matcher, &ticket, &sender));
            }
            Err(error) => self.app.clear_results(Some(error.to_string())),
        }
        true
    }

    fn receive_updates(&mut self) -> bool {
        let mut has_changed = false;
        for update in self.updates.try_iter() {
            if !update.ticket.is_current() {
                continue;
            }
            self.app.update(update.content);
            has_changed = true;
        }
        has_changed
    }

    fn request_preview(&mut self) {
        let wanted = self.app.selected_hit().map(|hit| (hit.path.clone(), hit.line_number));
        if wanted == self.previewed {
            return;
        }
        self.previewed = wanted.clone();
        self.previews.cancel();
        if let (Some((path, line_number)), Some(matcher)) = (wanted, self.matcher.clone()) {
            let ticket = self.previews.next();
            let (compressed, sender) = (self.args.compressed(), self.sender.clone());
            self.scope.spawn(move || {
                live::load_preview(&path, line_number, compressed, &matcher, &ticket, &sender);
            });
        }
    }

    fn open(&mut self, hit: &Hit, screen: &mut Screen) -> io::Result<()> {
        let result = screen.suspended(|| editor::open(&hit.path, hit.line_number))?;
        self.app.set_message(result.err());
        // The file may have been changed.
        self.previewed = None;
        Ok(())
    }
}
