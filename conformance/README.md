# Conformance reference

The oracle uses the framework at `5117d07fecbe5ebe6a6fbc556527044920b65cc5` and Stickers at `df8702aaac64032aad39bce0287de3b5e4318c85`. The framework imports the released Stickers v2.0.0 module. The demos use the local replacement declared by the pinned Stickers example module. Each probe runs in a temporary export of the corresponding revision with its own go.mod and go.sum.

## Source inventory

[Framework declarations and cases](fixtures/framework-inventory.tsv) and [Stickers declarations and cases](fixtures/stickers-inventory.tsv) use tab-separated columns. Each row identifies a public function, field, type, variable, constant, runnable entry point, example, benchmark, or test. The source column gives the path and line at the pinned revision. The contract column carries the Go signature or description. The Rust surface identifies the destination module, receiver family, or demo. The case group identifies the source behavior. Source test mentions index up to four same-package test functions that contain the member name. A name match helps locate assertions. Test execution and parity each require separate evidence.

| Framework behavior | Public Rust surface | Reference behavior and cases |
| --- | --- | --- |
| Page content and accessors | Page and layout | `page/page.go` defines a callback for each render. It receives the content box, model, navigation height, and footer height. `page/accessors_test.go` and `page/page_test.go` exercise normalized keys, footer labels, and border overrides. |
| Themes and palettes | Styles and palette registry | `styles/derive_test.go` and `styles/cascade_test.go` define contrast rejection and cascade behavior. `palettes.json` carries every named palette. The registry lists Dracula first and contains 22 themes. |
| Sizing, composition, focus and timers | Overlay, modal, notification, canvas | `overlays/sizing_test.go`, `overlays/grapheme_test.go`, `overlays/notification_config_test.go` and `tabapp/overlay_stack_test.go` cover geometry, partial wide cells, defaults and z-order. A base overlay uses 80% size, centers itself and blocks input. A notification uses a three-second default timeout. Missing exit keys and reserved bindings produce distinct errors. |
| Navigation and application messages | TabApp, model, section and event dispatch | `tabapp/messages.go` describes the messages and payloads. `tabapp/navigate_test.go`, `tabapp/keys_v2_test.go`, `tabapp/dispatch_test.go` and `tabapp/modes_test.go` exercise paths, key precedence, custom dispatch and modes. The initial state uses top compact navigation and two-second navigation timers. |
| Header, content and footer | TabApp frame and layout | `tabapp/view.go` creates sized boxes for the header and page. The footer renders labels from the resolved bindings. `tabapp/frame_test.go` exercises fill and border styles. `framework/initial`, `framework/resize`, `framework/modal` and `framework/dismiss` capture the whole application. |
| Modal builders | Overlay, modal and layout | `overlays/overlay.go` sizes an attached box or calls the content builder on each render. `examples/example-demo/settings.go` fills the settings modal with list, description and hint rows. |
| Terminal settings and effects | Terminal, input and command adapters | `tabapp/terminal_test.go` and `examples/example-demo/terminal_test.go` exercise reports, declarations and updates. The fixture state includes title, mouse mode, alternate screen and cursor position when present. |
| Example application | Framework demo | `examples/example-demo/header.go` uses a two-cell header. The home, catalog, themes, custom-theme, terminal and overlays pages build rows through the same framework layout. `render_test.go`, `eastasian_test.go` and `settings_test.go` specify application behavior. |

## Layout contracts

| Behavior | Public consumer | Concrete oracle case |
| --- | --- | --- |
| Ratio grid, remainder distribution | Rows and cells | `demo-1/initial`, `demo-1/resize` |
| Horizontal tracks | Columns and cells | `demo-2/initial`, `demo-2/resize` |
| Nested table, hit testing and scrolling | Cell content generator | `demo-3/down`, `demo-3/click-23-10`, `demo-3/wheel-down` |
| Nested and simple borders | Styled box, row and cell | `demo-6/key-b`, `demo-7/key-b` |
| Fixed-height rows and fixed-width cells | Row and cell sizing | `demo-8/key-m`, `demo-9/key-m` |
| Mixed sizing and mutation | Flexible and fixed tracks | `demo-10/key-m`, `layout/mutation` |
| Per-cell configuration and minimum constraints | Cell sizing, ratios and content | `demo-11/initial`, `demo-11/key-B`, `flexbox/cell_test.go`, `flexbox/distribute_test.go` |
| Row alignment | Box alignment | `demo-12/key-r` |
| Mouse selection, bounds and cursor | Coordinate lookup and content bounds | `demo-13/right`, `demo-13/click-65-19` |
| Overflow, clipping, Unicode and resize | Display cells and style | `layout/normal`, `layout/tiny`, `layout/zero`, `layout/resized` |
| Page and modal restoration | Page and modal content builders | `framework/resize`, `framework/modal`, `framework/dismiss` |

Stickers demos 4 and 5 exercise stand-alone tables. Demo 3 supplies the embedded table contract.

## Fixture transport

Each JSON snapshot identifies its case, viewport, state and frame. Rows contain runs of equal terminal cells. Each run records the count (`n`), grapheme (`s`), and display width (`w`). A wide grapheme occupies a leading cell and a zero-width continuation. Optional fields retain styling (`sgr`) and hyperlinks (`url` and `params`). The pinned Ultraviolet renderer interprets equivalent SGR sequences and emits a canonical sequence per style. The probe clips to the viewport. Rectangles use half-open display-cell coordinates. Driver source in [reference](reference/) specifies the inputs and their order.

## Reproduction

Use Python 3.12 or later, Git, Go with the pinned modules in its cache or reachable, and the locked Rust dependencies. The baseline uses Go 1.27.3, rustc 1.101.0, Cargo 1.101.0, Ratatui 0.29.0 with the crossterm feature and Crossterm 0.28.1. A Rust consumer imports the package through its library name `tuiframework`.

```sh
python3 conformance/regenerate.py --framework ../tuiframework --stickers /path/to/stickers --check --run-framework-tests
python3 conformance/check-scaffold.py
python3 conformance/compare.py conformance/fixtures/demos.json /path/to/rust-demos.json
```

Omit `--check` to write reference fixtures. The isolated consumer proof uses offline Cargo and a build/runtime PATH containing only Rust and native build tools. It also challenges the comparator with a wrong state value and a wrong frame cell.

## Run the Go example counterparts in Rust

Use the following Rust entry points for the executable examples in the pinned Go packages. Run `make test` for the integration tests and `make showcase` for the interactive settings examples.

| Go example | Rust counterpart |
| --- | --- |
| `page.ExampleNew` | Bind a key and build page content in [page_bindings_and_modal_builders](../tests/presentation.rs). |
| `styles.ExampleNewTheme` | Derive palette colors in [derived_colors_overrides_and_contrast_errors](../tests/presentation.rs). |
| `styles.ExampleThemeByName` | Find built-in themes in [all_palettes_match_the_live_registry](../tests/presentation.rs). |
| `overlays.ExampleNotification` | Create a warning in [modal_and_notification_match_go_over_wide_text_on_resize](../tests/presentation.rs). |
| `overlays.ExampleOverlay_CalculateDimensions`, `ExampleOverlay_Validate`, `ExampleCalculatePosition` | Size, validate and position an overlay in [positioning_sizing_and_fake_clock_stack](../tests/presentation.rs). |
| `overlays.ExampleNotificationSettings` | Select defaults in [process_defaults_reach_new_and_restyled_notifications](../tests/presentation.rs). |
| `overlays.ExampleCanvas` | Draw overlapping layers in [canvas_styles_links_cluster_boundaries_and_replacement](../tests/presentation.rs). |
| `tabapp.Example`, `ExampleTabApp_SetCustomMessageHandler` | Build a nested catalog and dispatch a custom message in the [application setup](../examples/example-demo/main.rs). |
| `tabapp.ExampleTabApp_Update` | Replay Tab and Escape and inspect application state in [framework_trace](../tests/conformance.rs). |
| `tabapp.ExampleTabApp_SetNavBarMode`, `ExampleTabApp_SetHeaderFrame` | Apply navigation modes and frame selections in the [settings editor](../examples/example-demo/settings.rs). |

## Measure rendering and input handling

Run `cargo bench --locked --offline --bench render` for 64 iterations per case with a 160 × 48 viewport. The command measures a top bar, a side bar, two modals plus a notification, and a Tab/Right key sequence. Each render case checks that identical application state produces the same final frame after 64 draws.

The Go counterpart uses the same navigation tree, header, viewport, overlay configuration and iteration count. Run the following from the pinned framework checkout.

```sh
go test -run '^$' -bench 'Benchmark(ViewTopBar|ViewSideBar|ViewWithOverlays|KeyPress)$' -benchtime=64x -count=1 ./tabapp
```

The Rust render measurement includes allocating and filling a Ratatui buffer. The Go measurement includes constructing the rendered string. Both measurements exclude writing to a terminal.

## Inspect fixture coverage

The [fixture report](fixture-report.tsv) names the passing Rust test for each of the 217 pinned reference rows. The row number distinguishes repeated events and captures at different sizes. Frame tests compare Ratatui cells, the palette tests compare colors and attributes, and the showcase test compares application state after each input. The [source inventory](fixtures/framework-inventory.tsv) also includes Go behaviors beyond these fixtures.

Run `make parity-report-check` to compare the observed results with the published table. Run `python3 conformance/report.py` to print the table offline. The reporter runs the Rust tests and checks each observed reference row against the input file. It exits with an error if a test fails or a fixture row has no completed comparison.

The [source evidence table](source-evidence.tsv) links each reviewed Go declaration, test or example to its Rust surface and named test. Run `python3 conformance/check-source-evidence.py` to validate each source reference and run the associated Rust test targets. Pass `--pending` to list unreviewed rows. Run `make source-parity-check` for acceptance. It fails if any framework inventory entry lacks a passing Rust test.

The [layout evidence table](layout-source-evidence.tsv) covers the flexbox library and the eleven gallery demos, including the table embedded in a layout. Each entry identifies a source declaration or test and the Rust case that exercises it. Run `make reference-check` to regenerate the expected layouts and demo interactions from the pinned Go checkouts. Run `make conformance` to replay them offline.
