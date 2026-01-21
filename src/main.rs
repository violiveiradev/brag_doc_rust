mod db;
mod models;

use crate::db::{
    delete_entry, init_db, load_entries, load_theme, save_entry, save_theme, update_entry,
};
use crate::models::{AppTheme, BragEntry};
use chrono::{Local, TimeZone};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::Line,
    widgets::{
        Block, Borders, Cell, Paragraph, Row, Scrollbar, ScrollbarOrientation, ScrollbarState,
        Table, TableState, Tabs,
    },
};
use std::{collections::HashMap, error::Error, io};

#[derive(Clone)]
enum InputMode {
    Normal,
    Editing,
}

enum AppTab {
    List,
    Add,
    Stats,
    Settings,
}

struct App {
    entries: Vec<BragEntry>,
    tab: AppTab,
    input: String,
    input_mode: InputMode,
    importance_input: String,
    tags_input: String,
    editing_field: usize, // 0: content, 1: tags, 2: importance, 3: date
    table_state: TableState,
    editing_id: Option<usize>,
    date_input: String,
    theme: AppTheme,
    settings_index: usize,
}

impl App {
    fn new(entries: Vec<BragEntry>) -> App {
        let mut table_state = TableState::default();
        if !entries.is_empty() {
            table_state.select(Some(0));
        }
        App {
            entries,
            tab: AppTab::List,
            input: String::new(),
            input_mode: InputMode::Normal,
            importance_input: String::new(),
            tags_input: String::new(),
            editing_field: 0,
            table_state,
            editing_id: None,
            date_input: Local::now().format("%d/%m/%Y %H:%M").to_string(),
            theme: AppTheme::Default,
            settings_index: 0,
        }
    }

    pub fn next(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        let i = match self.table_state.selected() {
            Some(i) => {
                if i >= self.entries.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    pub fn previous(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        let i = match self.table_state.selected() {
            Some(i) => {
                if i == 0 {
                    self.entries.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    fn theme_colors(&self) -> Theme {
        match self.theme {
            AppTheme::Default => Theme {
                border: Color::White,
                primary: Color::Cyan,
                secondary: Color::Yellow,
                tab_text: Color::White,
                highlight: Color::Yellow,
            },
            AppTheme::Matrix => Theme {
                border: Color::Green,
                primary: Color::Green,
                secondary: Color::DarkGray,
                tab_text: Color::Green,
                highlight: Color::Green,
            },
            AppTheme::Nord => Theme {
                border: Color::Rgb(143, 188, 187),
                primary: Color::Rgb(136, 192, 208),
                secondary: Color::Rgb(129, 161, 193),
                tab_text: Color::Rgb(216, 222, 233),
                highlight: Color::Rgb(136, 192, 208),
            },
            AppTheme::Sunset => Theme {
                border: Color::Rgb(255, 126, 95),
                primary: Color::Rgb(254, 180, 123),
                secondary: Color::Rgb(255, 236, 210),
                tab_text: Color::White,
                highlight: Color::Rgb(255, 126, 95),
            },
            AppTheme::Dracula => Theme {
                border: Color::Rgb(189, 147, 249),
                primary: Color::Rgb(139, 233, 253),
                secondary: Color::Rgb(80, 250, 123),
                tab_text: Color::Rgb(248, 248, 242),
                highlight: Color::Rgb(255, 121, 198),
            },
        }
    }
}

struct Theme {
    pub border: Color,
    pub primary: Color,
    pub secondary: Color,
    pub tab_text: Color,
    pub highlight: Color,
}

fn main() -> Result<(), Box<dyn Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Database
    let conn = init_db()?;

    // Migration check
    let json_path = dirs::home_dir().unwrap().join(".brag_doc.json");
    if json_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&json_path) {
            if let Ok(store) = serde_json::from_str::<models::BragStore>(&content) {
                for entry in store.entries {
                    save_entry(&conn, &entry).ok();
                }
                // Rename to avoid re-migration
                std::fs::rename(&json_path, json_path.with_extension("json.bak")).ok();
            }
        }
    }

    let entries = load_entries(&conn)?;
    let theme = load_theme(&conn).unwrap_or(AppTheme::Default);
    let mut app = App::new(entries);
    app.theme = theme;

    let res = run_app(&mut terminal, &mut app, &conn);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err);
    }

    Ok(())
}

fn run_app<B: Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    conn: &rusqlite::Connection,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            match app.input_mode {
                InputMode::Normal => match key.code {
                    KeyCode::Char('q') => return Ok(()),
                    KeyCode::Char('1') => app.tab = AppTab::List,
                    KeyCode::Char('2') => {
                        app.tab = AppTab::Add;
                        app.editing_id = None;
                        app.input.clear();
                        app.tags_input.clear();
                        app.importance_input.clear();
                        app.date_input = Local::now().format("%d/%m/%Y %H:%M").to_string();
                        app.editing_field = 0;
                    }
                    KeyCode::Char('3') => {
                        app.tab = AppTab::Stats;
                    }
                    KeyCode::Char('4') => {
                        app.tab = AppTab::Settings;
                    }
                    KeyCode::Char('i') if matches!(app.tab, AppTab::Add) => {
                        app.input_mode = InputMode::Editing;
                    }
                    KeyCode::Down | KeyCode::Char('j') if matches!(app.tab, AppTab::List) => {
                        app.next();
                    }
                    KeyCode::Up | KeyCode::Char('k') if matches!(app.tab, AppTab::List) => {
                        app.previous();
                    }
                    KeyCode::Char('e') if matches!(app.tab, AppTab::List) => {
                        if let Some(index) = app.table_state.selected() {
                            if let Some(entry) = app.entries.get(index) {
                                app.input = entry.content.clone();
                                app.tags_input = entry.tags.join(",");
                                app.date_input =
                                    entry.timestamp.format("%d/%m/%Y %H:%M").to_string();
                                app.importance_input = entry.importance.clone();
                                app.editing_id = Some(entry.id);
                                app.editing_field = 0;
                                app.tab = AppTab::Add;
                                app.input_mode = InputMode::Editing;
                            }
                        }
                    }
                    KeyCode::Char('x') if matches!(app.tab, AppTab::List) => {
                        if let Some(index) = app.table_state.selected() {
                            if let Some(entry) = app.entries.get(index) {
                                delete_entry(conn, entry.id).ok();
                                app.entries = load_entries(conn).unwrap_or_default();
                                // Adjust selection if last item was deleted
                                if app.table_state.selected().unwrap_or(0) >= app.entries.len()
                                    && !app.entries.is_empty()
                                {
                                    app.table_state.select(Some(app.entries.len() - 1));
                                } else if app.entries.is_empty() {
                                    app.table_state.select(None);
                                }
                            }
                        }
                    }
                    KeyCode::Down | KeyCode::Char('j') if matches!(app.tab, AppTab::Settings) => {
                        app.settings_index = (app.settings_index + 1) % 5;
                    }
                    KeyCode::Up | KeyCode::Char('k') if matches!(app.tab, AppTab::Settings) => {
                        if app.settings_index == 0 {
                            app.settings_index = 4;
                        } else {
                            app.settings_index -= 1;
                        }
                    }
                    KeyCode::Enter if matches!(app.tab, AppTab::Settings) => {
                        app.theme = match app.settings_index {
                            0 => AppTheme::Default,
                            1 => AppTheme::Matrix,
                            2 => AppTheme::Nord,
                            3 => AppTheme::Sunset,
                            _ => AppTheme::Dracula,
                        };
                        save_theme(conn, app.theme).ok();
                    }
                    _ => {}
                },
                InputMode::Editing => match key.code {
                    KeyCode::Enter => {
                        if app.editing_field == 0 {
                            app.editing_field = 1;
                        } else if app.editing_field == 1 {
                            app.editing_field = 2;
                        } else if app.editing_field == 2 {
                            app.editing_field = 3;
                        } else {
                            // Save entry
                            let tags = if app.tags_input.is_empty() {
                                vec![]
                            } else {
                                app.tags_input
                                    .split(',')
                                    .map(|s| s.trim().to_string())
                                    .collect()
                            };

                            // Parse date
                            let timestamp = if app.date_input.trim().is_empty() {
                                Local::now()
                            } else {
                                chrono::NaiveDateTime::parse_from_str(
                                    &app.date_input,
                                    "%d/%m/%Y %H:%M",
                                )
                                .map(|nd| Local.from_local_datetime(&nd).unwrap())
                                .unwrap_or_else(|_| Local::now())
                            };

                            if let Some(id) = app.editing_id {
                                let updated_entry = BragEntry {
                                    id,
                                    timestamp,
                                    content: app.input.drain(..).collect(),
                                    importance: app.importance_input.trim().to_uppercase(),
                                    tags,
                                };
                                update_entry(conn, &updated_entry).ok();
                                app.editing_id = None;
                            } else {
                                let new_entry = BragEntry {
                                    id: 0,
                                    timestamp,
                                    content: app.input.drain(..).collect(),
                                    importance: app.importance_input.trim().to_uppercase(),
                                    tags,
                                };
                                save_entry(conn, &new_entry).ok();
                            }

                            app.entries = load_entries(conn).unwrap_or_default();
                            app.tags_input.clear();
                            app.importance_input.clear();
                            app.date_input = Local::now().format("%d/%m/%Y %H:%M").to_string();
                            app.editing_field = 0;
                            app.input_mode = InputMode::Normal;
                            app.tab = AppTab::List;
                        }
                    }
                    KeyCode::Char(c) => {
                        if app.editing_field == 0 {
                            app.input.push(c);
                        } else if app.editing_field == 1 {
                            app.tags_input.push(c);
                        } else if app.editing_field == 2 {
                            app.importance_input.push(c);
                        } else {
                            if c == 'n' || c == 'N' {
                                app.date_input = Local::now().format("%d/%m/%Y %H:%M").to_string();
                            } else {
                                app.date_input.push(c);
                            }
                        }
                    }
                    KeyCode::Backspace => {
                        if app.editing_field == 0 {
                            app.input.pop();
                        } else if app.editing_field == 1 {
                            app.tags_input.pop();
                        } else if app.editing_field == 2 {
                            app.importance_input.pop();
                        } else {
                            app.date_input.pop();
                        }
                    }
                    KeyCode::Esc => {
                        app.input_mode = InputMode::Normal;
                        app.editing_id = None;
                        app.input.clear();
                        app.tags_input.clear();
                        app.importance_input.clear();
                        app.date_input = Local::now().format("%d/%m/%Y %H:%M").to_string();
                    }
                    _ => {}
                },
            }
        }
    }
}

fn ui(f: &mut Frame, app: &mut App) {
    let theme = app.theme_colors();
    let add_title = if app.editing_id.is_some() {
        "[2] Editar"
    } else {
        "[2] Adicionar"
    };
    let titles = vec!["[1] Listagem", add_title, "[3] Estatísticas", "[4] Config."];
    let size = f.size();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(
            [
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(1),
            ]
            .as_ref(),
        )
        .split(size);

    let index = match app.tab {
        AppTab::List => 0,
        AppTab::Add => 1,
        AppTab::Stats => 2,
        AppTab::Settings => 3,
    };
    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border))
                .title(" Brag Document "),
        )
        .select(index)
        .style(Style::default().fg(theme.primary))
        .highlight_style(
            Style::default()
                .fg(theme.highlight)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(tabs, chunks[0]);

    match app.tab {
        AppTab::List => draw_list(f, app, chunks[1]),
        AppTab::Add => draw_add(f, app, chunks[1]),
        AppTab::Stats => draw_stats(f, app, chunks[1]),
        AppTab::Settings => draw_settings(f, app, chunks[1]),
    }

    // Footer Legend
    let mut footer_text = vec![
        "(q) Sair".into(),
        " | ".into(),
        "(1-4) Abas".bold().fg(theme.primary),
    ];

    match app.tab {
        AppTab::List => {
            footer_text.extend_from_slice(&[
                " | ".into(),
                "(↑/↓) Navegar".into(),
                " | ".into(),
                "(e) Editar".bold().fg(theme.secondary),
                " | ".into(),
                "(x) Remover".bold().fg(Color::Red),
            ]);
        }
        AppTab::Add => match app.input_mode {
            InputMode::Normal => {
                footer_text.extend_from_slice(&[
                    " | ".into(),
                    "(i) Inserir/Editar".bold().fg(theme.highlight),
                ]);
            }
            InputMode::Editing => {
                footer_text.extend_from_slice(&[
                    " | ".into(),
                    "(Esc) Parar".into(),
                    " | ".into(),
                    "(Enter) Próximo/Salvar".bold().fg(theme.primary),
                ]);
            }
        },
        AppTab::Settings => {
            footer_text.extend_from_slice(&[
                " | ".into(),
                "(↑/↓) Navegar".into(),
                " | ".into(),
                "(Enter) Selecionar Tema".bold().fg(theme.highlight),
            ]);
        }
        _ => {}
    }

    let footer =
        Paragraph::new(Line::from(footer_text)).alignment(ratatui::layout::Alignment::Center);
    f.render_widget(footer, chunks[2]);
}

fn draw_list(f: &mut Frame, app: &mut App, area: Rect) {
    let theme = app.theme_colors();
    let header_cells = ["Data/Hora", "Atividade", "Imp.", "Tags"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(theme.primary)));
    let header = Row::new(header_cells)
        .style(Style::default().bg(Color::DarkGray)) // Header background
        .height(1)
        .bottom_margin(1);

    let rows = app.entries.iter().map(|item| {
        let height = item.content.chars().count() / (area.width as usize / 2) + 1;

        let cells = vec![
            Cell::from(item.timestamp.format("%d/%m %H:%M").to_string()),
            Cell::from(item.content.clone()),
            Cell::from(item.importance.clone()).style(Style::default().fg(theme.secondary)),
            Cell::from(item.tags.join(", ")).style(Style::default().fg(theme.primary)),
        ];
        Row::new(cells).height(height as u16).bottom_margin(0)
    });

    let t = Table::new(
        rows,
        [
            Constraint::Length(12),
            Constraint::Percentage(50),
            Constraint::Length(10),
            Constraint::Max(20),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .title(" Suas Conquistas "),
    )
    .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
    .highlight_symbol(">> ");

    f.render_stateful_widget(t, area, &mut app.table_state);

    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("↑"))
        .end_symbol(Some("↓"));

    let mut scrollbar_state =
        ScrollbarState::new(app.entries.len()).position(app.table_state.selected().unwrap_or(0));

    f.render_stateful_widget(
        scrollbar,
        area.inner(&ratatui::layout::Margin {
            vertical: 1,
            horizontal: 0,
        }),
        &mut scrollbar_state,
    );
}

fn draw_add(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme_colors();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints(
            [
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(0),
            ]
            .as_ref(),
        )
        .split(area);

    let input_title = if app.editing_id.is_some() {
        " Editando Atividade "
    } else {
        " O que você realizou? "
    };
    let input = Paragraph::new(app.input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 0) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .block(Block::default().borders(Borders::ALL).title(input_title));
    f.render_widget(input, chunks[0]);

    let tags = Paragraph::new(app.tags_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 1) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Tags (vírgula) "),
        );
    f.render_widget(tags, chunks[1]);

    let importance = Paragraph::new(app.importance_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 2) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Importância (ex: HIGH, BUGFIX, DONE) "),
        );
    f.render_widget(importance, chunks[2]);

    let date = Paragraph::new(app.date_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 3) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Data e Hora (DD/MM/AAAA HH:MM) "),
        );
    f.render_widget(date, chunks[3]);

    if let InputMode::Editing = app.input_mode {
        let active_chunk = match app.editing_field {
            0 => chunks[0],
            1 => chunks[1],
            2 => chunks[2],
            _ => chunks[3],
        };
        f.set_cursor(
            active_chunk.x
                + (if app.editing_field == 0 {
                    app.input.chars().count()
                } else if app.editing_field == 1 {
                    app.tags_input.chars().count()
                } else if app.editing_field == 2 {
                    app.importance_input.chars().count()
                } else {
                    app.date_input.chars().count()
                }) as u16
                + 1,
            active_chunk.y + 1,
        )
    }

    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("↑"))
        .end_symbol(Some("↓"));

    let mut scrollbar_state = ScrollbarState::new(4).position(app.editing_field);

    f.render_stateful_widget(
        scrollbar,
        area.inner(&ratatui::layout::Margin {
            vertical: 1,
            horizontal: 0,
        }),
        &mut scrollbar_state,
    );
}

fn draw_stats(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme_colors();
    let mut counts = HashMap::new();
    for entry in &app.entries {
        *counts.entry(entry.importance.clone()).or_insert(0) += 1;
    }

    let mut stats_text = vec![
        ratatui::text::Line::from(vec![
            "Total de Atividades: ".into(),
            app.entries.len().to_string().bold().cyan(),
        ]),
        ratatui::text::Line::from(""),
    ];

    let mut sorted_counts: Vec<_> = counts.into_iter().collect();
    sorted_counts.sort_by(|a, b| b.1.cmp(&a.1));

    for (imp, count) in sorted_counts.iter().take(5) {
        stats_text.push(ratatui::text::Line::from(vec![
            format!("{}: ", imp).fg(theme.secondary),
            count.to_string().into(),
        ]));
    }

    let p = Paragraph::new(stats_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .title(" Estatísticas de Impacto "),
    );
    f.render_widget(p, area);

    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("↑"))
        .end_symbol(Some("↓"));

    let mut scrollbar_state = ScrollbarState::new(1).position(0);

    f.render_stateful_widget(
        scrollbar,
        area.inner(&ratatui::layout::Margin {
            vertical: 1,
            horizontal: 0,
        }),
        &mut scrollbar_state,
    );
}

fn draw_settings(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme_colors();
    let themes = vec!["Default", "Matrix", "Nord", "Sunset", "Dracula"];

    let rows: Vec<Row> = themes
        .iter()
        .enumerate()
        .map(|(i, &name)| {
            let style = if i == app.settings_index {
                Style::default()
                    .fg(theme.highlight)
                    .add_modifier(Modifier::REVERSED)
            } else {
                Style::default()
            };
            Row::new(vec![Cell::from(name)]).style(style)
        })
        .collect();

    let t = Table::new(rows, [Constraint::Percentage(100)])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.border))
                .title(" Temas Disponíveis "),
        )
        .style(Style::default().fg(theme.tab_text));

    f.render_widget(t, area);

    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("↑"))
        .end_symbol(Some("↓"));
    let mut scrollbar_state = ScrollbarState::new(themes.len()).position(app.settings_index);
    f.render_stateful_widget(
        scrollbar,
        area.inner(&ratatui::layout::Margin {
            vertical: 1,
            horizontal: 0,
        }),
        &mut scrollbar_state,
    );
}
