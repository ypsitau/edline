# edline

A line editor for embedded systems.

## Features

- Line editing capabilities for embedded systems
- History recall (previous and next)
- UTF-8 and VT100 terminal control sequence handling
- Asynchronous operation compatible with embedded-io-async
- Minimal dependencies for lightweight usage
- Graphics output with a blinking underline cursor

The `no_std` feature is enabled by default. Disable default features to use
`RoundBuffer::print_buf` in a `std` environment.

Graphics output reserves two black pixel rows below each text row for the
cursor. `simple_task` handles blinking while waiting for input.
Custom input loops must poll `Editor::wait_cursor_blink` concurrently with the
input future, keeping that future alive across blinks.

## Example

```rust
use core::fmt::Write as _;
use embedded_io_async as io_async;
use static_cell::StaticCell;
use heapless::String;

pub async fn simple_task_console(
    writer: impl io_async::Write,
    mut reader: impl io_async::Read,
) {
    let mut sbuf_result: heapless::String<128> = heapless::String::new();
    let line_buf = {
        const BUFSIZE: usize = 128;
        static STATIC_CELL: StaticCell<[u8; BUFSIZE]> = StaticCell::new();
        STATIC_CELL.init([0u8; BUFSIZE])
    };
    let history_buf = {
        const BUFSIZE: usize = 1024;
        static STATIC_CELL: StaticCell<[u8; BUFSIZE]> = StaticCell::new();
        STATIC_CELL.init([0u8; BUFSIZE])
    };
    let config = edline::ConsoleConfig::default();
    let mut key_reader = serkey::Reader::new(reader);
    let mut terminal = edline::with_console(edline::tag::CharAttrMonoColor, line_buf, history_buf, writer, config);
    terminal.set_prompt("> ");
    terminal.begin().await;
    loop {
        let key = terminal.read_key(&mut key_reader).await;
        if let Ok(key) = key {
            match terminal.process_key(key).await {
                edline::Event::Entered => {
                    terminal.read_result_str(&mut sbuf_result).ok();
                    terminal.print(&sbuf_result).await;
                }
                _ => {}
            }
        }
    }
}
```

## License

This project is licensed under the MIT OR Apache-2.0 license.
