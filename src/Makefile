# # Variables
# CARGO = cargo
# TARGET_DIR = target/release
# EXEC = cop290_rust_spreadsheet # Adjusted to match the actual executable name
# ARGS = 999 18278 # Default arguments for rows and columns

# # Default target
# all: $(TARGET_DIR)/spreadsheet

# # Build the project in release mode
# $(TARGET_DIR)/spreadsheet:
# 	@mkdir -p $(TARGET_DIR) # Ensure the target directory exists
# 	$(CARGO) build --release
# 	@mv ../target/release/$(EXEC) $(TARGET_DIR)/spreadsheet # Rename the executable

# # Run the project in release mode with default arguments
# run: $(TARGET_DIR)/spreadsheet
# 	$(CARGO) run --release $(ARGS)

# # Run the project with custom arguments
# run-custom: $(TARGET_DIR)/$(EXEC)
# 	$(CARGO) run --release $(ARGS)

# # Clean the project
# clean:
# 	$(CARGO) clean
# 	rm -rf target/release

# # Format the code
# format:
# 	$(CARGO) fmt

# # Check for errors
# check:
# 	$(CARGO) check

# # Run tests
# test: $(TARGET_DIR)/$(EXEC)
# 	$(CARGO) test

# # Create a new binary target
# binary: $(TARGET_DIR)/$(EXEC)
# 	@echo "Creating a new binary..."
# 	@cp $(TARGET_DIR)/$(EXEC) $(TARGET_DIR)/new_binary

# # Help
# help:
# 	@echo "Usage:"
# 	@echo "  make all          - Build the project in release mode"
# 	@echo "  make run          - Run the project in release mode with default arguments"
# 	@echo "  make run-custom   - Run the project in release mode with custom arguments"
# 	@echo "  make clean        - Clean the project"
# 	@echo "  make format       - Format the code"
# 	@echo "  make check        - Check for errors"
# 	@echo "  make test         - Run tests"
# 	@echo "  make binary       - Create a new binary"




CARGO = cargo
TARGET_DIR = target/release
EXEC = cop290_rust_spreadsheet 
DEFAULT_ARGS =10 10 # Default arguments for rows and columns

# Default target
all: $(TARGET_DIR)/spreadsheet

# Build the project in release mode
$(TARGET_DIR)/spreadsheet:
	@mkdir -p $(TARGET_DIR) # Ensure the target directory exists
	$(CARGO) build --release
	@mv ../target/release/$(EXEC) $(TARGET_DIR)/spreadsheet # Rename the executable

# Run the project with default mode (moden)
run: 
	$(CARGO) run -- $(DEFAULT_ARGS)

# Run the project with extended mode 1 (modee)
ext1:
	$(CARGO) run --no-default-features --features modee -- $(DEFAULT_ARGS)

# Run the project with extended mode 2 (modev)
ext2:
	$(CARGO) run --no-default-features --features modev -- $(DEFAULT_ARGS)

# Clean the project
clean:
	$(CARGO) clean
	rm -rf target/release
	rm -f report.aux report.log report.pdf report.out report.fdb_latexmk report.fls report.toc


# Format the code
format:
	$(CARGO) fmt

# Check for errors
check:
	$(CARGO) check

# Run tests
test:
	$(CARGO) test

doc:
	$(CARGO) doc --open --all-features

coverage:
	cd .. && cargo tarpaulin --out Html --features "moden"

report: report.pdf


report.pdf: report.tex
	latexmk -pdf -f -interaction=nonstopmode report.tex

help:
	@echo "Usage:"
	@echo "  make              - Build the project in release mode"
	@echo "  make run          - Run the project with default mode (moden)"
	@echo "  make ext1         - Run the project with extended mode 1 (modee)"
	@echo "  make ext2         - Run the project with extended mode 2 (modev)"
	@echo "  make clean        - Clean the project"
	@echo "  make format       - Format the code"
	@echo "  make check        - Check for errors"
	@echo "  make test         - Run tests"
	@echo "  make report"      - Generate .pdf report
	@echo "  make doc          - Generate documentation"
	@echo "  make coverage      - Generate code coverage report"
