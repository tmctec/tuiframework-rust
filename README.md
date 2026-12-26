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
