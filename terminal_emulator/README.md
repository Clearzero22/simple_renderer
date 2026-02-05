# Terminal Emulator

A terminal emulator built with:
- `alacritty_terminal` - Core terminal emulation
- `winit` - Cross-platform windowing
- OpenGL (via `glow`) - Hardware-accelerated rendering (prepared for future implementation)

## Building

```bash
cd terminal_emulator
cargo build --release
```

## Running

```bash
cargo run --release
```

## Architecture

```
terminal_emulator/
├── src/
│   ├── main.rs          # Entry point
│   ├── config.rs        # Configuration structures
│   ├── terminal/        # PTY integration and terminal state
│   ├── renderer/        # OpenGL rendering pipeline
│   └── event_handler.rs # winit event loop and input handling
```

### Module Overview

- **`terminal/`** - Wraps `alacritty_terminal::Term` with PTY I/O
  - Creates pseudoterminal (PTY) for shell communication
  - Spawns event loop thread for PTY I/O
  - Provides interface for sending input and resizing

- **`renderer/`** - OpenGL rendering infrastructure
  - Vertex/fragment shaders for text rendering
  - Renderer structure for GPU operations
  - *Note: Full terminal grid rendering is TODO*

- **`event_handler.rs`** - Application lifecycle and events
  - winit `ApplicationHandler` implementation
  - Window creation and event processing
  - Keyboard input routing to terminal

- **`config.rs`** - Configuration structures (prepared for future use)

## Current Status

### Completed
- [x] Project structure with modular design
- [x] Terminal integration with PTY (shell spawning, I/O event loop)
- [x] OpenGL renderer skeleton (shaders, VAO/VBO setup)
- [x] Window creation and event handling (winit)
- [x] Keyboard input (Enter, Tab, Backspace, Escape, characters)
- [x] Window resize handling with terminal resize

### TODO
- [ ] Text rendering (font atlas, glyph rasterization, text shaping)
- [ ] Terminal grid drawing (render cells with colors/attributes)
- [ ] Complete keyboard input (modifiers, special keys, keyboard protocols)
- [ ] Mouse support (click, drag, scroll)
- [ ] Copy/paste support
- [ ] Clipboard operations via OSC 52
- [ ] Configuration file loading
- [ ] Scrolling support
- [ ] Proper damage tracking for efficient rendering
- [ ] Cursor rendering (block, underline, beam shapes)
- [ ] VI mode support
- [ ] Search functionality

## Design Notes

### Simplified Approach

This implementation prioritizes understanding the core concepts:

1. **Terminal Core** - Uses production-grade `alacritty_terminal` library
2. **Windowing** - Uses `winit` for cross-platform window management
3. **Rendering** - Infrastructure ready for OpenGL text rendering

The current version opens a window and spawns a shell, but doesn't render terminal content yet. The shell runs in the background PTY and receives keyboard input.

### Next Steps for Full Functionality

To make this a fully functional terminal emulator:

1. **Add font rendering** using `rustybuzz` for text shaping and `fontconfig` for system fonts
2. **Create texture atlas** for glyph caching
3. **Implement grid rendering** that draws terminal cells with proper colors
4. **Add damage tracking** to only redraw changed cells
5. **Integrate with terminal state** to access grid content for rendering

## References

- [Alacritty](https://github.com/alacritty/alacritty) - Reference implementation
- [alacritty_terminal](https://github.com/alacritty/alacritty/tree/main/alacritty_terminal) - Terminal emulation library
- [winit](https://github.com/rust-windowing/winit) - Window management
- [glow](https://github.com/grovesNL/glow) - OpenGL loader

## License

This project follows the same license as the Alacritty project (Apache 2.0 / MIT).
