use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span, Text},
    widgets::{
        Axis, Block, Borders, Chart, Dataset, Gauge, LineGauge, List, ListItem, Paragraph,
        Sparkline, Tabs,
    },
    Frame, Terminal,
};
use std::{
    error::Error,
    io,
    time::{Duration, Instant},
};
use rand::Rng;

pub struct MiningApp {
    pub should_quit: bool,
    pub hash_rate: f64,
    pub blocks_mined: u64,
    pub difficulty: String,
    pub current_nonce: u64,
    pub mining_progress: u16,
    pub hash_history: Vec<f64>,
    pub start_time: Instant,
}

impl Default for MiningApp {
    fn default() -> MiningApp {
        MiningApp {
            should_quit: false,
            hash_rate: 0.0,
            blocks_mined: 0,
            difficulty: "0000".to_string(),
            current_nonce: 0,
            mining_progress: 0,
            hash_history: vec![0.0; 60],
            start_time: Instant::now(),
        }
    }
}

impl MiningApp {
    pub fn tick(&mut self) {
        // Simulate mining activity
        let mut rng = rand::thread_rng();
        self.hash_rate = rng.gen_range(100.0..1000.0);
        self.current_nonce += rng.gen_range(1000..10000);
        self.mining_progress = (self.current_nonce % 100) as u16;
        
        // Update hash rate history
        self.hash_history.remove(0);
        self.hash_history.push(self.hash_rate);
        
        // Simulate finding a block occasionally
        if rng.gen_range(0..1000) < 5 {
            self.blocks_mined += 1;
            self.current_nonce = 0;
            self.mining_progress = 0;
        }
    }
}

pub async fn run_mining_tui() -> Result<(), Box<dyn Error>> {
    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create app and run it
    let app = MiningApp::default();
    let res = run_app(&mut terminal, app).await;

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

async fn run_app<B: Backend>(terminal: &mut Terminal<B>, mut app: MiningApp) -> io::Result<()> {
    let mut last_tick = Instant::now();
    let tick_rate = Duration::from_millis(250);

    loop {
        terminal.draw(|f| ui(f, &app))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => return Ok(()),
                    KeyCode::Esc => return Ok(()),
                    _ => {}
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.tick();
            last_tick = Instant::now();
        }
    }
}

fn ui<B: Backend>(f: &mut Frame<B>, app: &MiningApp) {
    let size = f.size();

    // Create main layout
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(size);

    // Title
    let title = Paragraph::new("🔺 SIERPINSKI PROTOCOL MINING TUI 🔺")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // Main content area
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    // Left panel - Mining stats
    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Length(6),
            Constraint::Min(0),
        ])
        .split(main_chunks[0]);

    // Mining statistics
    let elapsed = app.start_time.elapsed();
    let stats_text = vec![
        Line::from(vec![
            Span::styled("Hash Rate: ", Style::default().fg(Color::Yellow)),
            Span::styled(format!("{:.2} H/s", app.hash_rate), Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::styled("Blocks Mined: ", Style::default().fg(Color::Yellow)),
            Span::styled(format!("{}", app.blocks_mined), Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::styled("Current Nonce: ", Style::default().fg(Color::Yellow)),
            Span::styled(format!("{}", app.current_nonce), Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::styled("Difficulty: ", Style::default().fg(Color::Yellow)),
            Span::styled(app.difficulty.clone(), Style::default().fg(Color::Red)),
        ]),
        Line::from(vec![
            Span::styled("Uptime: ", Style::default().fg(Color::Yellow)),
            Span::styled(format!("{:.0}s", elapsed.as_secs()), Style::default().fg(Color::Green)),
        ]),
    ];

    let stats = Paragraph::new(stats_text)
        .block(Block::default().title("Mining Statistics").borders(Borders::ALL))
        .style(Style::default().fg(Color::White));
    f.render_widget(stats, left_chunks[0]);

    // Mining progress
    let progress = Gauge::default()
        .block(Block::default().title("Mining Progress").borders(Borders::ALL))
        .gauge_style(Style::default().fg(Color::Cyan))
        .percent(app.mining_progress)
        .label(format!("{}%", app.mining_progress));
    f.render_widget(progress, left_chunks[1]);

    // Recent activity log
    let log_items: Vec<ListItem> = vec![
        ListItem::new("🔍 Searching for fractal patterns..."),
        ListItem::new("⚡ FractalHash computation in progress"),
        ListItem::new("🌐 Connected to Sierpinski network"),
        ListItem::new("💎 Block validation successful"),
        ListItem::new("🔄 Difficulty adjustment applied"),
    ];

    let log = List::new(log_items)
        .block(Block::default().title("Activity Log").borders(Borders::ALL))
        .style(Style::default().fg(Color::White));
    f.render_widget(log, left_chunks[2]);

    // Right panel - Hash rate chart
    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(8)])
        .split(main_chunks[1]);

    // Hash rate chart
    let datasets = vec![Dataset::default()
        .name("Hash Rate")
        .marker(symbols::Marker::Dot)
        .style(Style::default().fg(Color::Cyan))
        .data(&app.hash_history.iter().enumerate().map(|(i, &rate)| (i as f64, rate)).collect::<Vec<_>>())];

    let chart = Chart::new(datasets)
        .block(Block::default().title("Hash Rate History").borders(Borders::ALL))
        .x_axis(
            Axis::default()
                .title("Time")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 60.0]),
        )
        .y_axis(
            Axis::default()
                .title("H/s")
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, 1000.0]),
        );
    f.render_widget(chart, right_chunks[0]);

    // Fractal visualization (simplified)
    let fractal_text = vec![
        Line::from("        ▲        "),
        Line::from("       ▲ ▲       "),
        Line::from("      ▲   ▲      "),
        Line::from("     ▲ ▲ ▲ ▲     "),
        Line::from("    ▲       ▲    "),
        Line::from("   ▲ ▲     ▲ ▲   "),
    ];

    let fractal = Paragraph::new(fractal_text)
        .block(Block::default().title("Sierpinski Fractal").borders(Borders::ALL))
        .style(Style::default().fg(Color::Magenta))
        .alignment(Alignment::Center);
    f.render_widget(fractal, right_chunks[1]);

    // Footer
    let footer = Paragraph::new("Press 'q' or 'Esc' to quit | Mining the infinite fractal...")
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(footer, chunks[2]);
}

