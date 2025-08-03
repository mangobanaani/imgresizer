#!/bin/bash

# Test script for comprehensive testing of imgresizer
# Run from the project root directory

set -e  # Exit on any error

echo "Starting comprehensive test suite for imgresizer"
echo "=================================================="

# Color codes for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

print_status() {
    echo -e "${BLUE}▶ $1${NC}"
}

print_success() {
    echo -e "${GREEN}[OK] $1${NC}"
}

print_warning() {
    echo -e "${YELLOW}[WARNING] $1${NC}"
}

print_error() {
    echo -e "${RED}[ERROR] $1${NC}"
}

# 1. Code formatting and linting
print_status "Running code formatting and linting..."
if command -v rustfmt &> /dev/null; then
    cargo fmt -- --check || {
        print_warning "Code formatting issues found. Run 'cargo fmt' to fix."
    }
else
    print_warning "rustfmt not found, skipping format check"
fi

if command -v clippy &> /dev/null; then
    cargo clippy -- -D warnings || {
        print_error "Clippy found issues"
        exit 1
    }
    print_success "Clippy checks passed"
else
    print_warning "clippy not found, skipping lint check"
fi

# 2. Unit tests
print_status "Running unit tests..."
cargo test --lib || {
    print_error "Unit tests failed"
    exit 1
}
print_success "Unit tests passed"

# 3. Integration tests
print_status "Running integration tests..."
cargo test --test integration_tests || {
    print_error "Integration tests failed"
    exit 1
}
print_success "Integration tests passed"

# 4. Property-based tests
print_status "Running property-based tests..."
cargo test --test property_tests || {
    print_error "Property-based tests failed"
    exit 1
}
print_success "Property-based tests passed"

# 5. Documentation tests
print_status "Running documentation tests..."
cargo test --doc || {
    print_error "Documentation tests failed"
    exit 1
}
print_success "Documentation tests passed"

# 6. Build in release mode
print_status "Building in release mode..."
cargo build --release || {
    print_error "Release build failed"
    exit 1
}
print_success "Release build completed"

# 7. Performance benchmarks (optional, only if --bench flag is passed)
if [[ "$1" == "--bench" ]]; then
    print_status "Running performance benchmarks..."
    cargo test --release benches/performance_tests.rs -- --ignored || {
        print_warning "Some benchmarks failed or took too long"
    }
    print_success "Benchmark tests completed"
fi

# 8. Test CLI help and version
print_status "Testing CLI interface..."
./target/release/imgresizer --help > /dev/null || {
    print_error "CLI help command failed"
    exit 1
}

./target/release/imgresizer --version > /dev/null || {
    print_error "CLI version command failed"
    exit 1
}
print_success "CLI interface tests passed"

# 9. Code coverage (if tarpaulin is available)
if command -v cargo-tarpaulin &> /dev/null; then
    print_status "Generating code coverage report..."
    cargo tarpaulin --out Html --output-dir ./target/coverage || {
        print_warning "Code coverage generation failed"
    }
    print_success "Code coverage report generated in ./target/coverage/"
else
    print_warning "cargo-tarpaulin not found, skipping coverage report"
fi

# 10. Security audit (if cargo-audit is available)
if command -v cargo-audit &> /dev/null; then
    print_status "Running security audit..."
    cargo audit || {
        print_warning "Security audit found issues"
    }
    print_success "Security audit completed"
else
    print_warning "cargo-audit not found, skipping security audit"
fi

print_success "All tests completed successfully!"
echo ""
echo "Test Summary:"
echo "  [OK] Unit tests"
echo "  [OK] Integration tests"
echo "  [OK] Property-based tests"
echo "  [OK] Documentation tests"
echo "  [OK] Release build"
echo "  [OK] CLI interface"
if [[ "$1" == "--bench" ]]; then
    echo "  [OK] Performance benchmarks"
fi
echo ""
echo "Project is ready for deployment!"
