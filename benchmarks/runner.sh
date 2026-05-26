#!/usr/bin/env bash
echo "Running Benchmarks for Context Sync POCs..."
echo "============================================="

echo "1. Python POC:"
cd ../prototypes/python
python3 run.py
cd ../../benchmarks

echo ""
echo "2. Go POC:"
cd ../prototypes/go
go run main.go
cd ../../benchmarks

echo ""
echo "3. Rust POC:"
cd ../prototypes/rust
cargo run --release
cd ../../benchmarks

echo "============================================="
echo "Benchmarks completed."
