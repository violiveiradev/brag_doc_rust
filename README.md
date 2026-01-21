# 🚀 Brag Document TUI

[![Rust](https://img.shields.io/badge/rust-stable-brightgreen.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

A powerful, sleek Terminal User Interface (TUI) to track your accomplishments, impact, and daily wins. Built with Rust and SQLite.

> [!TIP]
> **Why use a Brag Document?**
> Career growth isn't just about hard work; it's about making that work visible. A brag document helps you track your impact for performance reviews, promotions, and self-reflection.

---

## Features

- **Tabbed Navigation**: Easily switch between List, Add, Stats, and Settings.
- **Persistent Storage**: Uses SQLite for robust data management (automatically migrates legacy JSON files).
- **Custom Themes**: Choose from `Default`, `Matrix`, `Nord`, `Sunset`, and `Dracula`.
- **Impact Analytics**: Visualize your contribution distribution (HIGH, BUGFIX, DONE, etc.).
- **Fast Editing**: Quick edit and delete functionality directly from the list.
- **Tagging System**: Categorize your wins with comma-separated tags.
- **Flexible Dates**: Manual date entry or quick "Now" shortcut.

---

## Installation

### Prerequisites
- [Rust & Cargo](https://rustup.rs/)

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
- `e`: Edit selected entry.
- `x`: Remove selected entry.

### Add tab (`2`)
- `i`: Start editing fields.
- `Enter`: Move to the next field / Save entry.
- `Esc`: Cancel editing and return to Normal mode.
- `n` (in Date field): Automatically fill with current timestamp.

### Settings Tab (`4`)
- `j` / `Down`: Select theme.
- `k` / `Up`: Select theme.
- `Enter`: Apply and save theme.

---

## Themes

Experience `brag_doc` in your favorite color scheme:

| Theme | Description |
| :--- | :--- |
| **Default** | Clean and high-contrast. |
| **Matrix** | Classic terminal green. |
| **Nord** | Cold, pastel arctic colors. |
| **Sunset** | Warm gradients of orange and pink. |
| **Dracula** | The legendary dark theme. |

---

## Tech Stack

- **Language**: [Rust](https://www.rust-lang.org/) (Edition 2024)
- **TUI Framework**: [ratatui](https://github.com/ratatui-org/ratatui) & [crossterm](https://github.com/crossterm-rs/crossterm)
- **Database**: [rusqlite](https://github.com/rusqlite/rusqlite) (SQLite)
- **CLI Utilities**: [clap](https://github.com/clap-rs/clap), [dialoguer](https://github.com/console-rs/dialoguer)
- **Time Handling**: [chrono](https://github.com/chronotope/chrono)

---

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
