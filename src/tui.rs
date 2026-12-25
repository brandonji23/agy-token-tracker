use crate::state::{self, SessionSummary};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Gauge, Paragraph, Sparkline};
use ratatui::{Frame, Terminal};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartMode {
    Total,
    NonCache,
    Output,
}

impl ChartMode {
    fn next(self) -> Self {
        match self {
            ChartMode::Total => ChartMode::NonCache,
            ChartMode::NonCache => ChartMode::Output,
            ChartMode::Output => ChartMode::Total,
        }
    }

    fn label(self) -> &'static str {
        match self {
            ChartMode::Total => "Total/paso",
            ChartMode::NonCache => "In+Out/paso",
            ChartMode::Output => "Output/paso",
        }
    }
}

struct App {
    override_transcript: Option<PathBuf>,
    summary: SessionSummary,
    chart_mode: ChartMode,
    last_transcript_sig: Option<(PathBuf, u64, Option<SystemTime>)>,
    last_state_sig: Option<(u64, Option<SystemTime>)>,
    last_change: Instant,
}

impl App {
    fn new(override_transcript: Option<PathBuf>) -> Self {
        let summary = state::load_active_summary(override_transcript.as_deref());
        let mut app = Self {
            override_transcript,
            summary,
            chart_mode: ChartMode::Total,
            last_transcript_sig: None,
            last_state_sig: None,
            last_change: Instant::now(),
        };
        app.refresh(true);
        app
    }

    fn file_sig(path: &Path) -> Option<(u64, Option<SystemTime>)> {
        let meta = fs::metadata(path).ok()?;
        Some((meta.len(), meta.modified().ok()))
    }

    fn refresh(&mut self, force: bool) {
        let state_path = state::state_file_path();
        let state_sig = Self::file_sig(&state_path);
        let state_changed = state_sig != self.last_state_sig;

        let (resolved_path, _) =
            state::resolve_transcript_path(self.override_transcript.as_deref());
        let transcript_sig = resolved_path
            .as_ref()
            .and_then(|p| Self::file_sig(p).map(|(len, m)| (p.clone(), len, m)));

        let transcript_changed = transcript_sig != self.last_transcript_sig;

        if force || state_changed || transcript_changed {
            self.summary = state::load_active_summary(self.override_transcript.as_deref());
            self.last_state_sig = state_sig;
            self.last_transcript_sig = transcript_sig;
            if transcript_changed && !force {
                self.last_change = Instant::now();
            }
        }
    }

    fn is_recently_active(&self) -> bool {
        self.last_change.elapsed() < Duration::from_secs(15)
    }
}

pub fn run(override_transcript: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_loop(&mut terminal, App::new(override_transcript));

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    res
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    mut app: App,
) -> Result<(), Box<dyn std::error::Error>> {
    let tick_rate = Duration::from_millis(300);
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| draw_ui(f, &app))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        KeyCode::Char('m') => app.chart_mode = app.chart_mode.next(),
                        KeyCode::Char('r') => app.refresh(true),
                        _ => {}
                    }
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.refresh(false);
            last_tick = Instant::now();
        }
    }

    Ok(())
}

fn draw_ui(f: &mut Frame, app: &App) {
    let area = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Length(6), // Session totals
            Constraint::Length(5), // Last step
            Constraint::Length(3), // Cache gauge
            Constraint::Length(5), // Sparkline
            Constraint::Min(4),    // Recent steps
            Constraint::Length(1), // Footer
        ])
        .split(area);

    draw_header(f, chunks[0], app);
    draw_session(f, chunks[1], &app.summary);
    draw_last_step(f, chunks[2], &app.summary);
    draw_cache_gauge(f, chunks[3], &app.summary);
    draw_sparkline(f, chunks[4], app);
    draw_recent_steps(f, chunks[5], &app.summary);
    draw_footer(f, chunks[6]);
}

fn card_block<'a>(title: &'a str, color: Color) -> Block<'a> {
    Block::default()
        .title(Span::styled(
            format!(" {} ", title),
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray))
}

fn draw_header(f: &mut Frame, area: Rect, app: &App) {
    let status_span = if app.summary.steps.is_empty() {
        Span::styled("○ ESPERA", Style::default().fg(Color::Yellow))
    } else if app.is_recently_active() {
        Span::styled(
            "● LIVE",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled("● ACTIVO", Style::default().fg(Color::Cyan))
    };

    let model = app
        .summary
        .model
        .as_deref()
        .unwrap_or("sin sesión");

    let line = Line::from(vec![
        status_span,
        Span::raw("  "),
        Span::styled(
            model,
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
    ]);

    let p = Paragraph::new(line).block(card_block("Token Tracker", Color::Cyan));
    f.render_widget(p, area);
}

fn draw_session(f: &mut Frame, area: Rect, s: &SessionSummary) {
    let lines = vec![
        metric_line("Input", s.total_in, Color::Blue),
        metric_line("Cache", s.total_cache, Color::Green),
        metric_line("Output", s.total_out, Color::Magenta),
        Line::from(vec![
            Span::styled("Total  ", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled(
                state::format_num(s.grand_total()),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  ({} pasos)", s.steps.len()),
                Style::default().fg(Color::DarkGray),
            ),
        ]),
    ];

    let p = Paragraph::new(lines).block(card_block("Sesión", Color::Yellow));
    f.render_widget(p, area);
}

fn draw_last_step(f: &mut Frame, area: Rect, s: &SessionSummary) {
    let lines = vec![
        metric_line("Input", s.last_in, Color::Blue),
        metric_line("Cache", s.last_cache, Color::Green),
        metric_line("Output", s.last_out, Color::Magenta),
    ];

    let p = Paragraph::new(lines).block(card_block("Último paso", Color::Magenta));
    f.render_widget(p, area);
}

fn metric_line(label: &str, value: u64, color: Color) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{:<7}", label), Style::default().fg(color)),
        Span::styled(
            state::format_num(value),
            Style::default().fg(Color::White),
        ),
    ])
}

fn draw_cache_gauge(f: &mut Frame, area: Rect, s: &SessionSummary) {
    let ratio = s.cache_hit_ratio().clamp(0.0, 1.0);
    let pct = (ratio * 100.0).round() as u16;
    let gauge = Gauge::default()
        .block(card_block("Cache Hit", Color::Green))
        .gauge_style(
            Style::default()
                .fg(Color::Green)
                .bg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .ratio(ratio)
        .label(format!("{}%", pct));

    f.render_widget(gauge, area);
}

fn draw_sparkline(f: &mut Frame, area: Rect, app: &App) {
    let inner_width = area.width.saturating_sub(2) as usize;
    let values: Vec<u64> = app
        .summary
        .steps
        .iter()
        .map(|st| match app.chart_mode {
            ChartMode::Total => st.total(),
            ChartMode::NonCache => st.non_cache(),
            ChartMode::Output => st.output_tokens,
        })
        .collect();

    let slice = if values.len() > inner_width && inner_width > 0 {
        &values[values.len() - inner_width..]
    } else {
        &values[..]
    };

    let color = match app.chart_mode {
        ChartMode::Total => Color::Cyan,
        ChartMode::NonCache => Color::Yellow,
        ChartMode::Output => Color::Magenta,
    };

    let spark = Sparkline::default()
        .block(card_block(app.chart_mode.label(), color))
        .data(slice)
        .style(Style::default().fg(color));

    f.render_widget(spark, area);
}

fn draw_recent_steps(f: &mut Frame, area: Rect, s: &SessionSummary) {
    let max_rows = area.height.saturating_sub(2) as usize;
    let mut lines: Vec<Line> = Vec::new();

    if s.steps.is_empty() {
        lines.push(Line::from(Span::styled(
            "Esperando datos de agy...",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for st in s.steps.iter().rev().take(max_rows) {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("#{:<3}", st.step_index),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(
                    format!("i:{} ", state::format_compact(st.input_tokens)),
                    Style::default().fg(Color::Blue),
                ),
                Span::styled(
                    format!("c:{} ", state::format_compact(st.cache_read_tokens)),
                    Style::default().fg(Color::Green),
                ),
                Span::styled(
                    format!("o:{}", state::format_compact(st.output_tokens)),
                    Style::default().fg(Color::Magenta),
                ),
            ]));
        }
    }

    let p = Paragraph::new(lines).block(card_block("Pasos recientes", Color::Blue));
    f.render_widget(p, area);
}

fn draw_footer(f: &mut Frame, area: Rect) {
    let line = Line::from(vec![
        Span::styled("q", Style::default().fg(Color::Yellow)),
        Span::styled(" salir  ", Style::default().fg(Color::DarkGray)),
        Span::styled("m", Style::default().fg(Color::Yellow)),
        Span::styled(" gráfica  ", Style::default().fg(Color::DarkGray)),
        Span::styled("r", Style::default().fg(Color::Yellow)),
        Span::styled(" refrescar", Style::default().fg(Color::DarkGray)),
    ]);
    f.render_widget(Paragraph::new(line), area);
}
