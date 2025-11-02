#!/bin/bash
# Code quality checks for HW6

echo "=== Running code quality checks ==="

# Run cargo fmt check
echo ""
echo "Checking code formatting with rustfmt..."
cargo fmt -- --check
FMT_EXIT=$?

# Run clippy
echo ""
echo "Checking code quality with clippy..."
cargo clippy -- -D warnings
CLIPPY_EXIT=$?

echo ""
echo "=== Quality Check Results ==="
if [ $FMT_EXIT -eq 0 ]; then
    echo "✓ Formatting check passed"
else
    echo "✗ Formatting check failed - run 'cargo fmt' to fix"
fi

if [ $CLIPPY_EXIT -eq 0 ]; then
    echo "✓ Clippy check passed"
else
    echo "✗ Clippy check failed - review warnings above"
fi

# Exit with error if either check failed
if [ $FMT_EXIT -ne 0 ] || [ $CLIPPY_EXIT -ne 0 ]; then
    exit 1
fi

echo ""
echo "All quality checks passed!"
exit 0
