mod api;
mod db;
mod models;

use crate::api::generate_summary;

use crate::db::{
    delete_entry, export_entries_to_json, import_entries_from_json, init_db, load_ai_settings,
    load_entries, load_theme, save_ai_settings, save_entry, save_theme, update_entry,
};
use crate::models::{AiProvider, AiSettings, AppTheme, BragEntry};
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
        canvas::{Canvas, Context},
        BarChart, Block, Borders, Cell, Chart, Clear, Dataset, GraphType, Paragraph, Row,
        Scrollbar, ScrollbarOrientation, ScrollbarState, Table, TableState, Tabs, Wrap,
    },
};
use ratatui::symbols;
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
    accomplishment_input: String,
    input_mode: InputMode,
    category_input: String,
    action_input: String,
    impact_input: String,
    evidence_input: String,
    ai_summary_input: String,
    skills_input: String,
    editing_field: usize, // 0: accomplishment, 1: category, 2: action, 3: impact, 4: evidence, 5: skills, 6: date, 7: summary
    table_state: TableState,
    editing_id: Option<usize>,
    date_input: String,
    theme: AppTheme,
    settings_index: usize,
    show_detail: bool,
    ai_settings: AiSettings,
    settings_tab: usize, // 0: Theme, 1: AI
    notification: String,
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
            accomplishment_input: String::new(),
            input_mode: InputMode::Normal,
            category_input: String::new(),
            action_input: String::new(),
            impact_input: String::new(),
            evidence_input: String::new(),
            ai_summary_input: String::new(),
            skills_input: String::new(),
            editing_field: 0,
            table_state,
            editing_id: None,
            date_input: Local::now().format("%d/%m/%Y").to_string(), // Removed time from default input
            theme: AppTheme::Default,
            settings_index: 0,
            show_detail: false,
            ai_settings: AiSettings::default(),
            settings_tab: 0,
            notification: String::new(),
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
                bg: Color::Reset,
            },
            AppTheme::Matrix => Theme {
                border: Color::Green,
                primary: Color::Green,
                secondary: Color::DarkGray,
                tab_text: Color::Green,
                highlight: Color::Green,
                bg: Color::Black,
            },
            AppTheme::Nord => Theme {
                border: Color::Rgb(143, 188, 187),
                primary: Color::Rgb(136, 192, 208),
                secondary: Color::Rgb(129, 161, 193),
                tab_text: Color::Rgb(216, 222, 233),
                highlight: Color::Rgb(136, 192, 208),
                bg: Color::Rgb(46, 52, 64),
            },
            AppTheme::Sunset => Theme {
                border: Color::Rgb(255, 126, 95),
                primary: Color::Rgb(254, 180, 123),
                secondary: Color::Rgb(255, 236, 210),
                tab_text: Color::White,
                highlight: Color::Rgb(255, 126, 95),
                bg: Color::Rgb(43, 30, 22),
            },
            AppTheme::Dracula => Theme {
                border: Color::Rgb(189, 147, 249),
                primary: Color::Rgb(139, 233, 253),
                secondary: Color::Rgb(80, 250, 123),
                tab_text: Color::Rgb(248, 248, 242),
                highlight: Color::Rgb(255, 121, 198),
                bg: Color::Rgb(40, 42, 54),
            },
            AppTheme::Cyberpunk => Theme {
                border: Color::Rgb(255, 0, 255), // Hot Pink
                primary: Color::Rgb(0, 255, 255), // Cyan
                secondary: Color::Rgb(255, 255, 0), // Yellow
                tab_text: Color::White,
                highlight: Color::Rgb(255, 0, 255),
                bg: Color::Rgb(10, 10, 10),
            },
            AppTheme::Forest => Theme {
                border: Color::Rgb(34, 139, 34), // ForestGreen
                primary: Color::Rgb(144, 238, 144), // LightGreen
                secondary: Color::Rgb(210, 180, 140), // Tan
                tab_text: Color::Rgb(245, 245, 220), // Beige
                highlight: Color::Rgb(34, 139, 34),
                bg: Color::Rgb(11, 29, 18),
            },
            AppTheme::Synthwave => Theme {
                border: Color::Rgb(103, 58, 183), // Deep Purple
                primary: Color::Rgb(255, 64, 129), // Pink Accent
                secondary: Color::Rgb(0, 188, 212), // Cyan
                tab_text: Color::White,
                highlight: Color::Rgb(255, 64, 129),
                bg: Color::Rgb(31, 16, 51),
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
    pub bg: Color,
}

fn main() -> Result<(), Box<dyn Error>> {
    dotenv::dotenv().ok();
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
    let ai_settings = load_ai_settings(&conn).unwrap_or_default();
    let mut app = App::new(entries);
    app.theme = theme;
    app.ai_settings = ai_settings;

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
                    KeyCode::Char('q') => {
                        if app.show_detail {
                            app.show_detail = false;
                        } else {
                            return Ok(());
                        }
                    }
                    KeyCode::Esc => {
                        app.show_detail = false;
                    }
                    KeyCode::Enter if matches!(app.tab, AppTab::List) => {
                        app.show_detail = !app.show_detail;
                        app.notification.clear();
                    } 
                    KeyCode::Char('X') if matches!(app.tab, AppTab::List) => {
                        match export_entries_to_json(conn, "brag_export.json") {
                            Ok(_) => app.notification = "Exported to brag_export.json".to_string(),
                            Err(e) => app.notification = format!("Export Error: {}", e),
                        }
                    }
                    KeyCode::Char('M') if matches!(app.tab, AppTab::List) => {
                        match import_entries_from_json(conn, "brag_export.json") {
                            Ok(count) => {
                                app.notification = format!("Imported {} entries", count);
                                app.entries = load_entries(conn).unwrap_or_default();
                                if !app.entries.is_empty() {
                                    app.table_state.select(Some(0));
                                }
                            }
                            Err(e) => app.notification = format!("Import Error: {}", e),
                        }
                    }
                    KeyCode::Char('1') => app.tab = AppTab::List,
                    KeyCode::Char('2') => {
                        app.tab = AppTab::Add;
                        app.editing_id = None;
                        app.accomplishment_input.clear();
                        app.category_input.clear();
                        app.action_input.clear();
                        app.impact_input.clear();
                        app.evidence_input.clear();
                        app.ai_summary_input.clear();
                        app.skills_input.clear();
                        app.date_input = Local::now().format("%d/%m/%Y").to_string();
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
                         if !app.show_detail {
                            app.next();
                         }
                    }
                    KeyCode::Up | KeyCode::Char('k') if matches!(app.tab, AppTab::List) => {
                        if !app.show_detail {
                            app.previous();
                        }
                    }
                    KeyCode::Char('e') if matches!(app.tab, AppTab::List) => {
                        if let Some(index) = app.table_state.selected() {
                            if let Some(entry) = app.entries.get(index) {
                                app.accomplishment_input = entry.accomplishment.clone();
                                app.category_input = entry.category.clone();
                                app.action_input = entry.action.clone();
                                app.impact_input = entry.impact.clone();
                                app.evidence_input = entry.evidence.clone();
                                app.ai_summary_input = entry.ai_summary.clone();
                                app.skills_input = entry.skills.join(",");
                                app.date_input =
                                    entry.timestamp.format("%d/%m/%Y").to_string();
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
                        app.settings_index = (app.settings_index + 1) % 8;
                    }
                    KeyCode::Up | KeyCode::Char('k') if matches!(app.tab, AppTab::Settings) => {
                        if app.settings_index == 0 {
                            app.settings_index = 7;
                        } else {
                            app.settings_index -= 1;
                        }
                    }
                    KeyCode::Enter if matches!(app.tab, AppTab::Settings) => {
                        if app.settings_tab == 0 {
                            app.theme = match app.settings_index {
                                0 => AppTheme::Default,
                                1 => AppTheme::Matrix,
                                2 => AppTheme::Nord,
                                3 => AppTheme::Sunset,
                                4 => AppTheme::Dracula,
                                5 => AppTheme::Cyberpunk,
                                6 => AppTheme::Forest,
                                _ => AppTheme::Synthwave,
                            };
                            save_theme(conn, app.theme).ok();
                        } else {
                            app.input_mode = InputMode::Editing;
                        }
                    }
                    KeyCode::Tab if matches!(app.tab, AppTab::Settings) => {
                        app.settings_tab = (app.settings_tab + 1) % 2;
                        app.settings_index = 0;
                    }
                    KeyCode::Char('g') if matches!(app.tab, AppTab::Add) => {
                        // Generate AI Summary
                        if !app.accomplishment_input.is_empty() {
                            app.ai_summary_input = "Generating...".to_string();
                            terminal.draw(|f| ui(f, app))?; // Force redraw to show "Generating..."
                            
                            let temp_entry = BragEntry {
                                id: 0,
                                timestamp: Local::now(),
                                category: app.category_input.clone(),
                                accomplishment: app.accomplishment_input.clone(),
                                action: app.action_input.clone(),
                                impact: app.impact_input.clone(),
                                evidence: app.evidence_input.clone(),
                                ai_summary: String::new(),
                                skills: app.skills_input.split(',').map(|s| s.trim().to_string()).collect(),
                            };
                            
                            match generate_summary(&temp_entry, &app.ai_settings) {
                                Ok(summary) => app.ai_summary_input = summary,
                                Err(e) => app.ai_summary_input = format!("Error: {}", e),
                            }
                        }
                    }
                    _ => {}
                },
                InputMode::Editing => {
                    if matches!(app.tab, AppTab::Settings) {
                         match key.code {
                            KeyCode::Esc => {
                                // If cancelling in settings, reload from DB to discard changes
                                if let Ok(s) = load_ai_settings(conn) {
                                    app.ai_settings = s;
                                }
                                app.input_mode = InputMode::Normal;
                            }
                            KeyCode::Enter => {
                                // In settings, Enter in editing mode saves and returns to normal
                                save_ai_settings(conn, &app.ai_settings).ok();
                                app.input_mode = InputMode::Normal;
                            }
                            KeyCode::Char(c) => {
                                match app.settings_index {
                                    0 => {
                                        // Toggle provider
                                        app.ai_settings.provider = if matches!(app.ai_settings.provider, AiProvider::DeepSeek) {
                                            AiProvider::Ollama
                                        } else {
                                            AiProvider::DeepSeek
                                        };
                                    }
                                    1 => app.ai_settings.deepseek_api_key.push(c),
                                    2 => app.ai_settings.ollama_url.push(c),
                                    3 => app.ai_settings.ollama_model.push(c),
                                    _ => {}
                                }
                            }
                            KeyCode::Backspace => {
                                match app.settings_index {
                                    1 => { app.ai_settings.deepseek_api_key.pop(); }
                                    2 => { app.ai_settings.ollama_url.pop(); }
                                    3 => { app.ai_settings.ollama_model.pop(); }
                                    _ => {}
                                }
                            }
                            _ => {}
                         }
                    } else {
                        match key.code {
                            KeyCode::Char('g') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                                // Generate AI Summary (Copy of logic above)
                                if !app.accomplishment_input.is_empty() {
                                    app.ai_summary_input = "Generating...".to_string();
                                    terminal.draw(|f| ui(f, app))?;
                                    
                                    let temp_entry = BragEntry {
                                        id: 0,
                                        timestamp: Local::now(),
                                        category: app.category_input.clone(),
                                        accomplishment: app.accomplishment_input.clone(),
                                        action: app.action_input.clone(),
                                        impact: app.impact_input.clone(),
                                        evidence: app.evidence_input.clone(),
                                        ai_summary: String::new(),
                                        skills: app.skills_input.split(',').map(|s| s.trim().to_string()).collect(),
                                    };
                                    
                                    match generate_summary(&temp_entry, &app.ai_settings) {
                                        Ok(summary) => app.ai_summary_input = summary,
                                        Err(e) => app.ai_summary_input = format!("Error: {}", e),
                                    }
                                }
                            }
                            KeyCode::Enter => {
                                if app.editing_field < 7 {
                                    app.editing_field += 1;
                                } else {
                                    // Save entry
                                    let skills_list = if app.skills_input.is_empty() {
                                        vec![]
                                    } else {
                                        app.skills_input
                                            .split(',')
                                            .map(|s| s.trim().to_string())
                                            .collect()
                                    };

                                    // Parse date
                                    let timestamp = if app.date_input.trim().is_empty() {
                                        Local::now()
                                    } else {
                                        chrono::NaiveDate::parse_from_str(
                                            &app.date_input,
                                            "%d/%m/%Y",
                                        )
                                        .map(|nd| nd.and_hms_opt(0, 0, 0).unwrap())
                                        .map(|ndt| Local.from_local_datetime(&ndt).unwrap())
                                        .unwrap_or_else(|_| Local::now())
                                    };

                                    let entry_data = BragEntry {
                                        id: app.editing_id.unwrap_or(0),
                                        timestamp,
                                        category: app.category_input.trim().to_string(),
                                        accomplishment: app.accomplishment_input.drain(..).collect(),
                                        action: app.action_input.drain(..).collect(),
                                        impact: app.impact_input.drain(..).collect(),
                                        evidence: app.evidence_input.trim().to_string(),
                                        ai_summary: app.ai_summary_input.trim().to_string(),
                                        skills: skills_list,
                                    };

                                    if app.editing_id.is_some() {
                                        update_entry(conn, &entry_data).ok();
                                        app.editing_id = None;
                                    } else {
                                        save_entry(conn, &entry_data).ok();
                                    }

                                    app.entries = load_entries(conn).unwrap_or_default();
                                    app.category_input.clear();
                                    app.action_input.clear();
                                    app.impact_input.clear();
                                    app.evidence_input.clear();
                                    app.ai_summary_input.clear();
                                    app.skills_input.clear();
                                    app.date_input = Local::now().format("%d/%m/%Y").to_string();
                                    app.editing_field = 0;
                                    app.input_mode = InputMode::Normal;
                                    app.tab = AppTab::List;
                                }
                            }
                            KeyCode::Char(c) => {
                                match app.editing_field {
                                    0 => app.accomplishment_input.push(c),
                                    1 => app.category_input.push(c),
                                    2 => app.action_input.push(c),
                                    3 => app.impact_input.push(c),
                                    4 => app.evidence_input.push(c),
                                    5 => app.skills_input.push(c),
                                    6 => app.date_input.push(c),
                                    _ => {
                                        // 7 is ai_summary
                                        app.ai_summary_input.push(c);
                                    }
                                }
                            }
                            KeyCode::Backspace => {
                                match app.editing_field {
                                    0 => { app.accomplishment_input.pop(); }
                                    1 => { app.category_input.pop(); }
                                    2 => { app.action_input.pop(); }
                                    3 => { app.impact_input.pop(); }
                                    4 => { app.evidence_input.pop(); }
                                    5 => { app.skills_input.pop(); }
                                    6 => { app.date_input.pop(); }
                                    _ => { app.ai_summary_input.pop(); }
                                }
                            }
                            KeyCode::Esc => {
                                app.input_mode = InputMode::Normal;
                                app.editing_id = None;
                                app.accomplishment_input.clear();
                                app.category_input.clear();
                                app.action_input.clear();
                                app.impact_input.clear();
                                app.evidence_input.clear();
                                app.skills_input.clear();
                                app.date_input = Local::now().format("%d/%m/%Y").to_string();
                            }
                            _ => {}
                        }
                    }
                },
            }
        }
    }
}

fn ui(f: &mut Frame, app: &mut App) {
    let theme = app.theme_colors();
    let size = f.size();
    f.render_widget(Block::default().style(Style::default().bg(theme.bg)), size);

    let add_title = if app.editing_id.is_some() {
        "[2] Edit"
    } else {
        "[2] Add"
    };
    let titles = vec!["[1] List", add_title, "[3] Stats", "[4] Settings"];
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
        "(q) Quit".into(),
        " | ".into(),
        "(1-4) Tabs".bold().fg(theme.primary),
    ];

    if app.show_detail {
         // Draw modal over everything
        draw_detail_modal(f, app, size);
        footer_text = vec![
            "(Esc) Close Detail".bold().fg(theme.highlight),
        ];
    }

    match app.tab {
        AppTab::List => {
            footer_text.extend_from_slice(&[
                " | ".into(),
                "(↑/↓) Navigate".into(),
                " | ".into(),
                "(Enter) View Details".bold().fg(theme.highlight),
                " | ".into(),
                "(e) Edit".bold().fg(theme.secondary),
                " | ".into(),
                "(x) Remove".bold().fg(Color::Red),
                " | ".into(),
                "(Shift+x) Export".bold().fg(Color::Blue),
                " | ".into(),
                "(Shift+m) Import".bold().fg(Color::Green),
            ]);
        }
        AppTab::Add => match app.input_mode {
            InputMode::Normal => {
                footer_text.extend_from_slice(&[
                    " | ".into(),
                    "(i) Insert/Edit".bold().fg(theme.highlight),
                    " | ".into(),
                    "(g) Generate Summary".bold().fg(Color::Magenta),
                ]);
            }
            InputMode::Editing => {
                footer_text.extend_from_slice(&[
                    " | ".into(),
                    "(Esc) Stop".into(),
                    " | ".into(),
                    "(Enter) Next/Save".bold().fg(theme.primary),
                    " | ".into(),
                    "(Ctrl+g) Generate Summary".bold().fg(Color::Magenta),
                ]);
            }
        },
        AppTab::Settings => {
            footer_text.extend_from_slice(&[
                " | ".into(),
                "(↑/↓) Navigate".into(),
                " | ".into(),
                if app.settings_tab == 0 { "(Enter) Select Theme" } else { "(Enter) Edit Setting" }.bold().fg(theme.highlight),
                " | ".into(),
                "(Tab) Switch Tab".into(),
            ]);
        }
        _ => {}
    }

    let footer = if !app.notification.is_empty() {
        Paragraph::new(Line::from(vec![
            " Notification: ".bold().fg(theme.highlight),
            app.notification.clone().into(),
        ])).alignment(ratatui::layout::Alignment::Center)
    } else {
        Paragraph::new(Line::from(footer_text)).alignment(ratatui::layout::Alignment::Center)
    };
    f.render_widget(footer, chunks[2]);
}

fn draw_detail_modal(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme_colors();
    
    if let Some(index) = app.table_state.selected() {
        if let Some(entry) = app.entries.get(index) {
            let block = Block::default()
                .title(format!(" Details: {} ", entry.category))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.highlight));
            
            let area = centered_rect(60, 60, area);
            f.render_widget(Clear, area); // Clear background
            f.render_widget(block.clone(), area);

            let inner_area = block.inner(area);

            let text = vec![
                Line::from(vec!["Date: ".bold().fg(theme.primary), entry.timestamp.format("%d/%m/%Y %H:%M").to_string().into()]),
                Line::from(""),
                Line::from(vec!["Accomplishment:".bold().fg(theme.primary)]),
                Line::from(entry.accomplishment.clone()),
                Line::from(""),
                Line::from(vec!["Action:".bold().fg(theme.primary)]),
                Line::from(entry.action.clone()),
                Line::from(""),
                Line::from(vec!["Impact:".bold().fg(theme.primary)]),
                Line::from(entry.impact.clone()),
                Line::from(""),
                Line::from(vec!["Evidence:".bold().fg(theme.primary)]),
                Line::from(entry.evidence.clone()),
                Line::from(""),
                Line::from(vec!["AI Summary:".bold().fg(Color::Magenta)]),
                Line::from(if entry.ai_summary.is_empty() { "N/A" } else { &entry.ai_summary }),
                 Line::from(""),
                Line::from(vec!["Skills:".bold().fg(theme.primary)]),
                Line::from(entry.skills.join(", ")),
            ];

            let p = Paragraph::new(text)
                .wrap(Wrap { trim: true })
                .scroll((0, 0)); // Could add scrolling if needed
            
            f.render_widget(p, inner_area);
        }
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}

fn draw_list(f: &mut Frame, app: &mut App, area: Rect) {
    let theme = app.theme_colors();
    let header_cells = ["Date", "Category", "Accomplishment", "Action", "Impact", "Evidence", "Summary", "Skills"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(theme.primary)));
    let header = Row::new(header_cells)
        .style(Style::default().bg(Color::DarkGray)) // Header background
        .height(1)
        .bottom_margin(1);

    let rows = app.entries.iter().map(|item| {
        let height = item.accomplishment.chars().count() / (area.width as usize / 4) + 1;

        let cells = vec![
            Cell::from(item.timestamp.format("%d/%m/%Y").to_string()),
            Cell::from(item.category.clone()).style(Style::default().fg(theme.secondary)),
            Cell::from(item.accomplishment.clone()),
            Cell::from(item.action.clone()),
            Cell::from(item.impact.clone()),
            Cell::from(item.evidence.clone()),
            Cell::from(item.ai_summary.clone()),
            Cell::from(item.skills.join(", ")).style(Style::default().fg(theme.primary)),
        ];
        Row::new(cells).height(height as u16).bottom_margin(0)
    });

    let t = Table::new(
        rows,
        [
            Constraint::Length(12),
            Constraint::Length(15),
            Constraint::Percentage(20),
            Constraint::Percentage(15),
            Constraint::Percentage(15),
            Constraint::Length(10),
            Constraint::Length(15), // Summary
            Constraint::Max(20),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .title(" Your Accomplishments "),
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
                Constraint::Length(3), // Accomplishment
                Constraint::Length(3), // Category
                Constraint::Length(5), // Action
                Constraint::Length(5), // Impact
                Constraint::Length(5), // Evidence
                Constraint::Length(3), // Skills
                Constraint::Length(3), // Date
                Constraint::Length(5), // AI Summary
                Constraint::Min(0),
            ]
            .as_ref(),
        )
        .split(area);

    let input_title = if app.editing_id.is_some() {
        " Editing Accomplishment "
    } else {
        " What did you achieve? "
    };
    let accomplishment = Paragraph::new(app.accomplishment_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 0) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .block(Block::default().borders(Borders::ALL).title(input_title));
    f.render_widget(accomplishment, chunks[0]);

    let category = Paragraph::new(app.category_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 1) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .block(Block::default().borders(Borders::ALL).title(" Category "));
    f.render_widget(category, chunks[1]);

    // Helper to calculate cursor position in text (simple line-based calculation)
    // Returns (scroll_offset, cursor_x, cursor_y)
    let calc_cursor_position = |text: &str, area: Rect| -> (u16, u16, u16) {
        let width = area.width.saturating_sub(2) as usize;
        if width == 0 { return (0, 0, 0); }
        let height = area.height.saturating_sub(2) as usize;

        let char_count = text.chars().count();
        let cursor_y = if width > 0 { (char_count / width) as u16 } else { 0 };
        let cursor_x = (char_count % width) as u16;

        let scroll = if cursor_y >= height as u16 {
            cursor_y - height as u16 + 1
        } else {
            0
        };

        (scroll, cursor_x, cursor_y)
    };
    
    // Action
    let (action_scroll, action_cx, action_cy) = calc_cursor_position(&app.action_input, chunks[2]);
    let action = Paragraph::new(app.action_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 2) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .wrap(Wrap { trim: false })
        .scroll((action_scroll, 0))
        .block(Block::default().borders(Borders::ALL).title(" Actions "));
    f.render_widget(action, chunks[2]);

    // Impact
    let (impact_scroll, impact_cx, impact_cy) = calc_cursor_position(&app.impact_input, chunks[3]);
    let impact = Paragraph::new(app.impact_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 3) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .wrap(Wrap { trim: false })
        .scroll((impact_scroll, 0))
        .block(Block::default().borders(Borders::ALL).title(" Impact "));
    f.render_widget(impact, chunks[3]);

    // Evidence
    let (evidence_scroll, evidence_cx, evidence_cy) = calc_cursor_position(&app.evidence_input, chunks[4]);
    let evidence = Paragraph::new(app.evidence_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 4) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .wrap(Wrap { trim: false })
        .scroll((evidence_scroll, 0))
        .block(Block::default().borders(Borders::ALL).title(" Evidence "));
    f.render_widget(evidence, chunks[4]);

    let skills = Paragraph::new(app.skills_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 5) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Skills (comma separated) "),
        );
    f.render_widget(skills, chunks[5]);

    let date = Paragraph::new(app.date_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 6) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Date (DD/MM/YYYY) "),
        );
    f.render_widget(date, chunks[6]);

    let (summary_scroll, summary_cx, summary_cy) = calc_cursor_position(&app.ai_summary_input, chunks[7]);
    let ai_summary = Paragraph::new(app.ai_summary_input.as_str())
        .style(match (app.input_mode.clone(), app.editing_field) {
            (InputMode::Editing, 7) => Style::default().fg(theme.highlight),
            _ => Style::default(),
        })
        .wrap(Wrap { trim: false })
        .scroll((summary_scroll, 0))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" AI Summary (Press Ctrl+g to generate) "),
        );
    f.render_widget(ai_summary, chunks[7]);


    if let InputMode::Editing = app.input_mode {
        let active_chunk = chunks[app.editing_field];
        
        if [2, 3, 4, 7].contains(&app.editing_field) {
             let (cx, cy) = match app.editing_field { 
                    2 => (action_cx, action_cy.saturating_sub(action_scroll)),
                    3 => (impact_cx, impact_cy.saturating_sub(impact_scroll)),
                    4 => (evidence_cx, evidence_cy.saturating_sub(evidence_scroll)),
                    7 => (summary_cx, summary_cy.saturating_sub(summary_scroll)),
                    _ => (0, 0)
                };
                
            f.set_cursor(
                active_chunk.x + cx + 1,
                active_chunk.y + cy + 1,
            );
        } else {
            f.set_cursor(
                active_chunk.x
                    + (match app.editing_field {
                        0 => app.accomplishment_input.chars().count() as u16,
                        1 => app.category_input.chars().count() as u16,
                        5 => app.skills_input.chars().count() as u16,
                        6 => app.date_input.chars().count() as u16,
                        _ => 0,
                    })
                    + 1,
                active_chunk.y + 1,
            );
        }
    }

    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("↑"))
        .end_symbol(Some("↓"));

    let mut scrollbar_state = ScrollbarState::new(8).position(app.editing_field);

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

    if app.entries.is_empty() {
        let p = Paragraph::new("No data available yet. Start by adding some accomplishments!")
            .style(Style::default().fg(theme.secondary))
            .alignment(ratatui::layout::Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.border))
                    .title(" Performance Analytics "),
            );
        f.render_widget(p, area);
        return;
    }

    // Main layout: Top (Title/Total), Middle (Bar + Line), Bottom (Pie/Skills)
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Summary
            Constraint::Percentage(45), // Bar Chart & Line Graph
            Constraint::Min(0), // Skills Chart
        ])
        .split(area);

    // Summary Header
    let total_entries = app.entries.len();
    let summary = Paragraph::new(vec![
        Line::from(vec![
            "Total Accomplishments: ".into(),
            total_entries.to_string().bold().fg(theme.primary),
            " | ".into(),
            "Tracked Skills: ".into(),
            app.entries.iter().flat_map(|e| &e.skills).count().to_string().bold().fg(theme.secondary),
        ])
    ])
    .alignment(ratatui::layout::Alignment::Center)
    .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(theme.primary)));
    f.render_widget(summary, main_chunks[0]);

    // Middle Row: Bar Chart (Categories) vs Line Graph (Time)
    let mid_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_chunks[1]);

    // 1. Bar Chart: Categories
    let mut category_counts = HashMap::new();
    for entry in &app.entries {
        if !entry.category.is_empty() {
            *category_counts.entry(entry.category.clone()).or_insert(0) += 1;
        }
    }
    let mut sorted_cats: Vec<_> = category_counts.into_iter().collect();
    sorted_cats.sort_by(|a, b| b.1.cmp(&a.1));
    let bar_data: Vec<(&str, u64)> = sorted_cats.iter().map(|(c, count)| (c.as_str(), *count as u64)).collect();

    let bar_chart = BarChart::default()
        .block(Block::default().title(" Categories Distribution ").borders(Borders::ALL))
        .data(&bar_data)
        .bar_width(10)
        .bar_gap(2)
        .bar_style(Style::default().fg(theme.primary))
        .value_style(Style::default().fg(Color::Black).bg(theme.primary).add_modifier(Modifier::BOLD));
    f.render_widget(bar_chart, mid_chunks[0]);

    // 2. Line Graph: Activity Over Time (Mental Count by Month)
    let mut date_counts: HashMap<String, u64> = HashMap::new();
    for entry in &app.entries {
        let month_key = entry.timestamp.format("%Y-%m").to_string();
        *date_counts.entry(month_key).or_insert(0) += 1;
    }
    let mut sorted_dates: Vec<_> = date_counts.into_iter().collect();
    sorted_dates.sort(); // Sort by key string (YYYY-MM)
    
    let dataset_data: Vec<(f64, f64)> = sorted_dates.iter().enumerate()
        .map(|(i, &(_, count))| (i as f64, count as f64))
        .collect();

    let max_y = sorted_dates.iter().map(|&(_, count)| count).max().unwrap_or(1) as f64;

    let dataset = Dataset::default()
        .name("Accomplishments")
        .marker(symbols::Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(theme.highlight))
        .data(&dataset_data);

    let chart = Chart::new(vec![dataset])
        .block(Block::default().title(" Progress Over Time (Monthly) ").borders(Borders::ALL))
        .x_axis(ratatui::widgets::Axis::default()
            .title("Time (Months)")
            .style(Style::default().fg(theme.primary))
            .bounds([0.0, dataset_data.len() as f64])
            .labels(vec!["Start".into(), format!("{}m", sorted_dates.len()).into()]))
        .y_axis(ratatui::widgets::Axis::default()
            .title("Volume")
            .style(Style::default().fg(theme.primary))
            .bounds([0.0, max_y + 1.0])
            .labels(vec!["0".into(), max_y.to_string().into()]));
    f.render_widget(chart, mid_chunks[1]);

    // Bottom Row: Pie Chart (Skills) + Legend
    let bottom_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(main_chunks[2]);

    let mut skill_counts = HashMap::new();
    for entry in &app.entries {
        for skill in &entry.skills {
            if !skill.trim().is_empty() {
                *skill_counts.entry(skill.to_lowercase().trim().to_string()).or_insert(0) += 1;
            }
        }
    }
    let mut sorted_skills: Vec<_> = skill_counts.into_iter().collect();
    sorted_skills.sort_by(|a, b| b.1.cmp(&a.1));
    let top_skills = sorted_skills.into_iter().take(5).collect::<Vec<_>>();
    let total_top_skills: u64 = top_skills.iter().map(|(_, c)| c).sum();

    let colors = [Color::Cyan, Color::Magenta, Color::Yellow, Color::Green, Color::Blue];

    let canvas = Canvas::default()
        .block(Block::default().title(" Skill Distribution ").borders(Borders::ALL))
        .x_bounds([-10.0, 10.0])
        .y_bounds([-10.0, 10.0])
        .paint(|ctx: &mut Context| {
            let mut start_angle = 0.0;
            
            for (i, (_, count)) in top_skills.iter().enumerate() {
                let sweep = (*count as f64 / total_top_skills as f64) * 360.0;
                let color = colors[i % colors.len()];
                
                let steps = 30;
                for step in 0..steps {
                    let a1 = (start_angle + (step as f64 / steps as f64) * sweep).to_radians();
                    let a2 = (start_angle + ((step + 1) as f64 / steps as f64) * sweep).to_radians();
                    
                    let x1 = a1.cos() * 8.0;
                    let y1 = a1.sin() * 8.0;
                    let x2 = a2.cos() * 8.0;
                    let y2 = a2.sin() * 8.0;
                    
                    ctx.draw(&ratatui::widgets::canvas::Line { x1, y1, x2, y2, color });
                    
                    if step == 0 {
                        ctx.draw(&ratatui::widgets::canvas::Line { x1: 0.0, y1: 0.0, x2: x1, y2: y1, color });
                    }
                    if step == steps - 1 {
                        ctx.draw(&ratatui::widgets::canvas::Line { x1: 0.0, y1: 0.0, x2: x2, y2: y2, color });
                    }
                }
                start_angle += sweep;
            }
        });
    f.render_widget(canvas, bottom_chunks[0]);

    // Legend for skills
    let mut legend_text = vec![Line::from("Top 5 Skills:".bold().fg(theme.primary))];
    for (i, (skill, count)) in top_skills.iter().enumerate() {
        let color = colors[i % colors.len()];
        let percentage = (*count as f64 / total_top_skills as f64) * 100.0;
        legend_text.push(Line::from(vec![
            " ■ ".fg(color),
            format!("{}: ", skill).into(),
            format!("{:.1}%", percentage).bold().fg(color),
        ]));
    }

    let legend = Paragraph::new(legend_text)
        .block(Block::default().borders(Borders::ALL).title(" Legend "))
        .wrap(Wrap { trim: true });
    f.render_widget(legend, bottom_chunks[1]);
}

fn draw_settings(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme_colors();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    let titles = vec![" Theme ", " AI Settings "];
    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::BOTTOM))
        .select(app.settings_tab)
        .style(Style::default().fg(theme.primary))
        .highlight_style(Style::default().fg(theme.highlight).add_modifier(Modifier::BOLD));
    f.render_widget(tabs, chunks[0]);

    if app.settings_tab == 0 {
        draw_theme_settings(f, app, chunks[1]);
    } else {
        draw_ai_settings(f, app, chunks[1]);
    }
}

fn draw_theme_settings(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme_colors();
    let themes = vec!["Default", "Matrix", "Nord", "Sunset", "Dracula", "Cyberpunk", "Forest", "Synthwave"];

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
                .title(" Available Themes "),
        )
        .style(Style::default().fg(theme.tab_text));

    f.render_widget(t, area);
}

fn draw_ai_settings(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme_colors();
    let settings_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Provider
            Constraint::Length(3), // DeepSeek Key
            Constraint::Length(3), // Ollama URL
            Constraint::Length(3), // Ollama Model
            Constraint::Min(0),
        ])
        .split(area);

    let provider_style = if app.settings_index == 0 && matches!(app.input_mode, InputMode::Editing) {
        Style::default().fg(theme.highlight)
    } else if app.settings_index == 0 {
        Style::default().fg(theme.secondary)
    } else {
        Style::default()
    };
    let provider = Paragraph::new(app.ai_settings.provider.as_str())
        .style(provider_style)
        .block(Block::default().borders(Borders::ALL).title(" AI Provider (Press any key to toggle in Edit mode) "));
    f.render_widget(provider, settings_chunks[0]);

    let ds_style = if app.settings_index == 1 && matches!(app.input_mode, InputMode::Editing) {
        Style::default().fg(theme.highlight)
    } else if app.settings_index == 1 {
        Style::default().fg(theme.secondary)
    } else {
        Style::default()
    };
    let masked_key: String = app.ai_settings.deepseek_api_key.chars().map(|_| '*').collect();
    let ds_key = Paragraph::new(masked_key)
        .style(ds_style)
        .block(Block::default().borders(Borders::ALL).title(" DeepSeek API Key "));
    f.render_widget(ds_key, settings_chunks[1]);

    let url_style = if app.settings_index == 2 && matches!(app.input_mode, InputMode::Editing) {
        Style::default().fg(theme.highlight)
    } else if app.settings_index == 2 {
        Style::default().fg(theme.secondary)
    } else {
        Style::default()
    };
    let url = Paragraph::new(app.ai_settings.ollama_url.as_str())
        .style(url_style)
        .block(Block::default().borders(Borders::ALL).title(" Ollama Base URL "));
    f.render_widget(url, settings_chunks[2]);

    let model_style = if app.settings_index == 3 && matches!(app.input_mode, InputMode::Editing) {
        Style::default().fg(theme.highlight)
    } else if app.settings_index == 3 {
        Style::default().fg(theme.secondary)
    } else {
        Style::default()
    };
    let model = Paragraph::new(app.ai_settings.ollama_model.as_str())
        .style(model_style)
        .block(Block::default().borders(Borders::ALL).title(" Ollama Model Name "));
    f.render_widget(model, settings_chunks[3]);
    
    // Set cursor for AI settings
    if let InputMode::Editing = app.input_mode {
        if app.settings_tab == 1 {
            let active_chunk = settings_chunks[app.settings_index];
            let cx = match app.settings_index {
                1 => app.ai_settings.deepseek_api_key.chars().count() as u16,
                2 => app.ai_settings.ollama_url.chars().count() as u16,
                3 => app.ai_settings.ollama_model.chars().count() as u16,
                _ => 0,
            };
            f.set_cursor(active_chunk.x + cx + 1, active_chunk.y + 1);
        }
    }
}
