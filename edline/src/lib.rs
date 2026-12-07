//! edline: A line editor for embedded systems
//!
//! Simple usage example:
//!
//! ```rust
//! use core::fmt::Write as _;
//! use embedded_io_async as io_async;
//! use static_cell::StaticCell;
//! use heapless::String;
//!
//! pub async fn simple_task_console(
//!     writer: impl io_async::Write,
//!     mut reader: impl io_async::Read,
//! ) {
//!     let mut sbuf_result: heapless::String<128> = heapless::String::new();
//!     let line_buf = {
//!         const BUFSIZE: usize = 128;
//!         static STATIC_CELL: StaticCell<[u8; BUFSIZE]> = StaticCell::new();
//!         STATIC_CELL.init([0u8; BUFSIZE])
//!     };
//!     let history_buf = {
//!         const BUFSIZE: usize = 1024;
//!         static STATIC_CELL: StaticCell<[u8; BUFSIZE]> = StaticCell::new();
//!         STATIC_CELL.init([0u8; BUFSIZE])
//!     };
//!     let config = edline::ConsoleConfig::default();
//!     let mut key_reader = serkey::Reader::new(reader);
//!     let mut terminal = edline::with_console(edline::tag::CharAttrMonoColor, line_buf, history_buf, writer, config);
//!     terminal.set_prompt("> ");
//!     terminal.begin().await;
//!     loop {
//!         let key = terminal.read_key(&mut key_reader).await;
//!         if let Ok(key) = key {
//!             match terminal.process_key(key).await {
//!                 edline::Event::Entered => {
//!                     terminal.read_result_str(&mut sbuf_result).ok();
//!                     terminal.print(&sbuf_result).await;
//!                 }
//!                 _ => {}
//!             }
//!         }
//!     }
//! }
//! ```

#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

mod terminal;
mod color;
mod char_attr;
mod round_buffer;
mod console_output;
mod graphics_output;
mod utf8_accumulator;

pub use serkey;
pub use embedded_keycode as keycode;
pub use terminal::*;
pub use round_buffer::{RoundBuffer, RoundBufferMarker, WrappedRoundBuffer};
pub use color::Color;
