# COP290 Rust Spreadsheet

A terminal-based spreadsheet application written in Rust for the COP290 course, extending the original C spreadsheet lab with advanced formula/bulk operations, CSV import/export, dependency inspection, data visualization, and a Vim-inspired interface.

## Authors

- Gangula Hari Charani
- G Vinuthna
- S Sanjitha

## Features & Modes

The project supports three compile-time feature modes configured in `Cargo.toml`:

- **Normal Mode (`moden`, default):** Core spreadsheet grid, cell assignment, arithmetic and range formulas, DFS-based cycle detection, and viewport scrolling.
- **Extended Normal Mode (`modee`):** Adds CSV import/export, dependency and reverse-dependency inspection, `FOR...DO` loop bulk operations, cell highlighting, terminal histogram plotting, and adaptive terminal resizing.
- **Vim Mode (`modev`):** Provides a modal Vim-like terminal UI with Normal (`h`/`j`/`k`/`l` navigation), Insert (`i`), and Command (`:`) modes alongside extended commands.

## Repository Structure

- `Cargo.toml` — Package metadata (`cop290_rust_spreadsheet`, Rust 2021 edition), dependencies (`term_size`, `crossterm`, `colored`), and feature flags (`moden`, `modee`, `modev`).
- `src/main.rs` — CLI entrypoint, dimension validation (`1..=999` rows, `1..=18278` columns), and command loops for `moden`, `modee`, and `modev`.
- `src/lib.rs` — Library exports.
- `src/spreadsheet.rs` — Grid representation, terminal rendering, scrolling, and output toggling.
- `src/expression.rs` — Expression parsing and evaluation.
- `src/formula_1.rs` — Formula evaluation (`SUM`, `AVG`, `MIN`, `MAX`, `STDEV`, `SLEEP`, arithmetic) and dependency-aware recalculation.
- `src/depend.rs` — Dependency tracking and cycle detection.
- `src/extn.rs` — Extended mode features (CSV I/O, highlighting, histograms, loop operations, adaptive terminal display).
- `src/vim.rs` — Vim-style modal interface (`modev`).
- `src/Makefile` — Convenience targets for building, running modes, testing, coverage, and compiling the LaTeX report.
- `src/report.tex` — LaTeX technical report describing the architecture and implementation.
- `tests/` — Integration and unit tests.

### Branches

- `main` — Primary branch containing the unified codebase (`moden`, `modee`, `modev`), `Makefile`, and `report.tex`.
- Feature/development branches: `Hari`, `sanjitha`, `vim`, `extension_normal`, `Haricharani`.

## Prerequisites

- [Rust & Cargo](https://www.rust-lang.org/tools/install) (Edition 2021)
- Optional:
  - `latexmk` (to compile `src/report.tex` into PDF)
  - `cargo-tarpaulin` (for HTML test coverage reports)

## Building & Running

All commands take `<rows>` (`1` to `999`) and `<columns>` (`1` to `18278`, corresponding to `A`–`ZZZ`) as CLI arguments.

### Using Cargo (from repository root)

- **Build (release):**
  ```bash
  cargo build --release
  ```
- **Run Normal Mode (`moden`, default):**
  ```bash
  cargo run -- 10 10
  ```
- **Run Extended Normal Mode (`modee`):**
  ```bash
  cargo run --no-default-features --features modee -- 10 10
  ```
- **Run Vim Mode (`modev`):**
  ```bash
  cargo run --no-default-features --features modev -- 10 10
  ```

### Using `src/Makefile` (from `src/`)

```bash
cd src
make          # Build release binary (outputs target/release/spreadsheet)
make run      # Run default Normal Mode (10 10)
make ext1     # Run Extended Normal Mode (modee, 10 10)
make ext2     # Run Vim Mode (modev, 10 10)
make test     # Run cargo test
make check    # Run cargo check
make format   # Run cargo fmt
make doc      # Build and open cargo docs for all features
make coverage # Generate tarpaulin HTML coverage report
make report   # Compile report.tex to PDF using latexmk
make clean    # Clean build and LaTeX artifacts
make help     # Show available Makefile targets
```

## Usage & Commands

### Formulas & Expressions

Assign values or formulas using `<cell>=<expression>` (e.g., `A1=10`, `B1=A1+5`, `C1=SUM(A1:A10)`):

- **Arithmetic:** `+`, `-`, `*`, `/` on integer constants and cell references (division by zero yields `ERR`).
- **Range Functions:** `SUM(<c1>:<c2>)`, `AVG(<c1>:<c2>)`, `MIN(<c1>:<c2>)`, `MAX(<c1>:<c2>)`, `STDEV(<c1>:<c2>)`.
- **Utility:** `SLEEP(<value_or_cell>)`.
- **Cycle Detection:** Circular dependencies are detected via DFS and rejected before updating the sheet.

### Normal Mode (`moden`)

- `<cell>=<expression>` — Assign a value or formula to a cell.
- `w` / `a` / `s` / `d` — Scroll the viewport up / left / down / right by 10 rows/columns.
- `scroll_to <cell>` — Jump the viewport to the specified cell (e.g., `scroll_to C5`).
- `disable_output` / `enable_output` — Disable or re-enable printing the spreadsheet grid.
- `q` — Quit the application.

### Extended Normal Mode (`modee`)

Supports all Normal Mode commands plus:

- `ICSV <filename>` — Import spreadsheet data from a CSV file.
- `ECSV <filename>` — Export spreadsheet data to a CSV file.
- `H` — Highlight cells.
- `PRINT_DEP <cell>` — Print dependencies of `<cell>`.
- `PRINT_REVDEP <cell>` — Print reverse dependencies of `<cell>`.
- `FOR(<var>,<start>,<stop>)DO(<formula>)` — Execute bulk loop operations over a range.
- `PRINT()` — Print sheet output.
- `HISTO(<c1>:<c2>)` — Render a histogram for the specified cell range.
- `check_formula <c1> <c2>` — Check formulas across a range.
- `DISP_VAL(<c1>:<c2>)` — Display evaluated values for a range.
- `DISP_FORM(<c1>:<c2>)` — Display formulas for a range.

### Vim Mode (`modev`)

- **Normal Mode (default):** Navigate cells using `h` (left), `j` (down), `k` (up), and `l` (right).
- **Insert Mode (`i`):** Enter integer values directly into the selected cell.
- **Command Mode (`:`):** Enter commands (supports Normal and Extended Mode commands).
