# Brag Document TUI

[![Rust](https://img.shields.io/badge/rust-stable-brightgreen.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

A powerful, high-performance Terminal User Interface (TUI) to track your accomplishments, impact, and skill growth. Built with Rust and SQLite.

> [!TIP]
> **Why use a Brag Document?**
> Career growth isn't just about hard work; it's about making that work visible. A brag document helps you track your impact for performance reviews, promotions, and self-reflection.

---

## Features

- **Tabbed Navigation**: Easily switch between List, Add, Stats, and Settings.
- **Professional Terminology**: Focused on industry-standard terms: Accomplishments, Actions, Impact, and Evidence.
- **AI-Powered Summaries**: Automatically generate concise summaries using **DeepSeek** or **Ollama** (locally hosted).
- **Advanced Performance Analytics**:
    - **Category Distribution**: Bar charts showing focus areas.
    - **Progress Over Time**: Monthly activity line graphs.
    - **Skill Distribution**: Visual breakdown of your top skills.
- **Custom Themes & Immersive Backgrounds**: Choose from 8 vibrant themes with matching terminal backgrounds.
- **Details View**: Deep-dive into any entry with a focused modal view.
- **Persistent Storage**: Robust SQLite-backed data management.

---

## Installation

### Prerequisites
- [Rust & Cargo](https://rustup.rs/)
- (Optional) [Ollama](https://ollama.com/) for local AI generation.

### Build & Run
```bash
# Clone the repository
git clone https://github.com/your-username/brag_doc.git
cd brag_doc

# Build the release version
cargo build --release

# Run the application
./target/release/brag_doc
```

---

## Usage Guide

### General Shortcuts
- `1-4`: Switch between tabs.
- `q`: Quit the application.

### List Tab (`1`)
- `j` / `Down`: Navigate list.
- `k` / `Up`: Navigate list.
- `Enter`: View full details modal.
- `e`: Edit selected entry.
- `x`: Remove selected entry.
- `Shift + x`: Export entries to `brag_export.json`.
- `Shift + m`: Import entries from `brag_export.json`.

### Add Tab (`2`)
- `i`: Start editing fields.
- `Enter`: Move to the next field / Save entry.
- `Esc`: Cancel editing and return to Normal mode.
- `g`: Generate AI Summary (Normal mode).
- `Ctrl + g`: Generate AI Summary (Editing mode).

### Stats Tab (`3`)

The Stats tab provides a comprehensive overview of your professional trajectory:

- **Categories Distribution**: A bar chart reflecting the volume of work across different pillars (e.g., Coding, Mentorship, Architecture).
- **Progress Over Time**: A monthly activity graph to track your consistency and "brag" density.
- **Skill Mastery**: A custom-drawn skill distribution chart highlighting your top 5 most utilized skills, along with a detailed percentage legend.

---

### Settings Tab (`4`)
- `Tab`: Switch between **Theme** and **AI Settings** sub-tabs.
- **Theme Selection**:
    - `j` / `k`: Navigate themes.
    - `Enter`: Apply and save theme.
- **AI Settings**:
    - `Enter`: Edit setting.
    - `Esc`: Stop editing / Discard changes.
    - (Edit Mode) `Enter`: Save setting and exit edit mode.

---

## AI Configuration

The application supports two AI providers for summary generation:

1. **DeepSeek**: Requires an API key in your `.env` or via Settings.
2. **Ollama**: Run models locally (default: `llama3`). Ensure Ollama is running at `http://localhost:11434`.

---

## Themes

| Theme | Description |
| :--- | :--- |
| **Default** | Clean and high-contrast. |
| **Matrix** | Classic terminal green. |
| **Nord** | Cold, pastel arctic colors with Nord background. |
| **Sunset** | Warm gradients of orange and pink. |
| **Dracula** | The legendary dark theme. |
| **Cyberpunk** | High-contrast neon pink and cyan. |
| **Forest** | Calming earthy greens and sage. |
| **Synthwave** | Retro-futuristic purple and pink. |

---

## Tech Stack

- **Language**: [Rust](https://www.rust-lang.org/) (Edition 2024)
- **TUI Framework**: [ratatui](https://github.com/ratatui-org/ratatui) & [crossterm](https://github.com/crossterm-rs/crossterm)
- **Database**: [rusqlite](https://github.com/rusqlite/rusqlite) (SQLite)
- **Time Handling**: [chrono](https://github.com/chronotope/chrono)

---

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
