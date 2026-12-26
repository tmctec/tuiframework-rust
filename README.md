# tuiframework-rust

Build keyboard-driven terminal applications in Rust. Use pages for navigation, flexbox rows and cells for responsive content, and overlays for dialogs and notifications. The framework renders through Ratatui.

## Run the gallery

From the framework checkout, run `make demo`. Press Space to enter the gallery, Tab to move between examples, and Q to quit. Run `make demo-3` to try the table inside a flexbox cell or `make demo-13` to try mouse selection. Run `make help` to list all eleven demo targets.

Run `make showcase` to open the framework settings editor and nested page catalog.

## Build an application

Place your application beside the framework checkout. Add this entry to the application's Cargo manifest. Cargo resolves the package as `tuiframework-rust`. Rust source imports the library as `tuiframework`.

```toml
[dependencies]
tuiframework-rust = { path = "../tuiframework-rust" }
```

Use this program as `src/main.rs`. The first cell reserves 12 columns. The second cell uses the remaining width.

```rust
use tuiframework::layout::{Cell, Row};
use tuiframework::page::Page;
use tuiframework::tabapp::TabApp;
use tuiframework::terminal;

fn main() -> std::io::Result<()> {
    let mut app: TabApp = TabApp::default();
    let mut page = Page::new("Device");
    page.set_content(|grid, _, _, _| {
        grid.push(
            Row::new()
                .cell(Cell::new(1, 1).fixed_width(12).text("Device"))
                .cell(Cell::new(1, 1).text("Ready")),
        );
    });
    app.add_page(page).expect("unique page name");
    terminal::run(&mut app)
}
```

Run `cargo run` from the application directory. Resize the terminal to change the width of the second cell. Press Ctrl+C to exit.

## Use the Go framework APIs from Rust

| Go package or example | Rust entry point | How to use it |
| --- | --- | --- |
| `page` | `page::Page` | Give each page a unique name. Call `set_content` with a closure that fills the page's flexbox on each render. |
| `tabapp` | `tabapp::{TabApp, Model, Msg, Command}` | Pass application state to `TabApp::new`. Add pages with `add_page`. Use `Msg::Custom` and `on_message` for application actions. |
| `styles` | `styles::{all_themes, theme_by_name, Theme}` | Look up a named theme, handle an unknown name, and send the selected theme to `TabApp::update` in `Msg::Theme`. |
| `overlays` | `overlays::{Overlay, OverlayStack}` | Build a modal or notification and pass it to `TabApp::show` with the current elapsed time. Keep the returned ID to dismiss that overlay with `hide_by_id`. Handle invalid overlay settings through the returned error. |
| `internal/keyname` | `terminal::key_name`, `page::normalize_key` | Convert a Crossterm key event to its binding name. Both a literal space and the name `space` match the space-bar binding. |
| `examples/example-demo` | `examples/example-demo` | Run `make showcase` for the settings editor, page catalog, themes and overlays. |
| Stickers flexbox | `layout::{FlexBox, Row, Cell}` | Add fixed-width cells for controls and ratio-sized cells for content. Run `make demo-10` to change sizing interactively. |

### Handle input and state

Bind a page action with `Page::bind_key`. Supply a label to display it in the footer. Use `TabApp::bind` for application-wide actions. Ctrl+C and Ctrl+Q exit the application. A modal can capture ordinary keys while it is open. Use `Model::custom` to keep application state across page changes.

### Choose a terminal adapter

Use `terminal::run` for a terminal session with keyboard input, resize events and cleanup on exit. For a deterministic test, send `Msg::Key` or `Msg::Resize` to `TabApp::update` with an elapsed duration. Inspect the returned commands and render into a Ratatui buffer. Advance the clock and call `tick` to test expiration. The headless example demonstrates a manual clock, a command sink and a test screen. Run it with `cargo run --locked --example headless`.

## Test and inspect the framework

| Command | Result |
| --- | --- |
| `make test` | Runs the library, example, integration and documentation tests. |
| `make conformance` | Compares the Rust implementation with the checked-in Go reference fixtures. Prepare the locked Cargo dependencies with `cargo fetch --locked` before working offline. |
| `make test-terminal` | Opens the gallery and every numbered demo in a pseudo-terminal and checks terminal restoration. |
| `make quickstart` | Compiles the documented external client offline and checks its terminal output and exit. |
| `make docs-run` | Serves the Rust API reference on the build host at `http://127.0.0.1:8000/tuiframework/`. |

The runtime and gallery use Rust. Generating reference data requires the pinned Go framework and Stickers sources. [Reference inputs and reproduction](conformance/README.md)

The crate uses the MIT license. [Framework license](LICENSE) · [Stickers license](conformance/STICKERS-LICENSE)
