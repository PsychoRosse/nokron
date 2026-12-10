# Nokron

**Nokron** is a modular, cross-platform engine for games and applications, written entirely in Rust.

The project aims to provide a lightweight and flexible foundation for building real-time applications, with a focus on performance, safety, and an ergonomic API.

## Features

- **ECS** — Custom Entity Component System built around sparse sets.
- **Plugin System** — Modular architecture for extending engine functionality.
- **Scheduler** — Flexible system execution and stage management.
- **Window Management** — Cross-platform windowing and input handling powered by `winit`.
- **Graphics** — GPU rendering abstraction built on top of `wgpu`.
- **Math** — Custom 2D and 3D mathematics library, including vectors, matrices, and quaternions.
- **Pure Rust** — Built with Rust and its ecosystem.

## Architecture

Nokron is organized into several independent crates:

| Crate | Description |
|---|---|
| `nokron-app` | Main application interface and engine initialization |
| `nokron-ecs` | Entity Component System |
| `nokron-window` | Window management, input, and timing |
| `nokron-graphics` | Graphics and rendering |
| `nokron-math` | Mathematics library |
| `nokron-main` | Main application entry point |

## Project Status

Nokron is currently under active development. Its architecture and APIs are evolving, and breaking changes should be expected.

## License

Licensed under either of:

- MIT License
- Apache License, Version 2.0

at your option.
