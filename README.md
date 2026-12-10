# cells

This is a small simulation of collisions in 2D space. The focus was to come up with a way to optimize collisisons, which is done by doing the space partitioning algorithm. Cells are grouped into collission buckets by space and only check collisions with nearby cells.

This was a small hand-coding exercise in the age of AI. Written mostly by hand with some things done with Claude Code, mostly bug fixes and Rust-specific quirks (I am learning Rust!). Also actual math for kinematic collision because I am lazy. This README.md was written by hand!

## Demo

## Requirements

- Rust (edition 2024)
- I ran this on Linux but theoretically should work everywhere.

## Getting started

```bash
git clone https://github.com/yuribz/cells.git
cd cells
cargo run --release
```

## Built with

- [macroquad](https://github.com/not-fl3/macroquad) 0.4. This is the main rendering library. It's very simple to use and reminds me of Processing.
- [ordered-float](https://github.com/reem/rust-ordered-float). This was used to be able to group collission buckets by float coordinates. Rust `f32` and other float types are not hashable.

## Author

Yuri Bukhradze
