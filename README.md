# backjet

> A lightweight Rust library for injecting synthetic mouse clicks into windows (**even when they're in the background**)!

Through platform-native APIs, this crate delivers click events directly to target windows without requiring them to be focused or even visible on top. Making it a great option for interacting with windows programatically *and subtly*.

## Features

- **Background click injection**: send clicks to windows without bringing them to focus
- **Cross-platform**: native support for Windows and macOS
- **Window enumeration**: list all visible windows with their title, PID, and unique ID
- **Minimal API**: two functions: `list_windows()` and `click()`
- **Zero runtime dependencies**: only platform-specific system crates

## Usage

```rust
use backjet::{list_windows, click};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // List all visible windows
    let windows = list_windows()?;

    for window in &windows {
        println!("[{}] {} (pid: {})", window.window_id, window.title, window.pid);
    }

    // Click at position (100, 200) in the first window
    if let Some(target) = windows.first() {
        click(target, 100.0, 200.0)?;
        println!("Clicked on '{}'", target.title);
    }

    Ok(())
}
```

### Finding a specific window

```rust
let windows = backjet::list_windows()?;

let notepad = windows.iter()
    .find(|w| w.title.contains("Notepad"))
    .expect("Notepad not found");

backjet::click(notepad, 50.0, 50.0)?;
```

## Requirements

- Rust 2024 edition (1.85+)
- **Windows**: No special setup needed
- **macOS**: Accessibility permissions must be granted to the calling process

## License

[MPL-2.0](https://www.mozilla.org/en-US/MPL/2.0/)
