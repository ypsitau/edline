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
//! pub async fn simple_task_console(writer: impl io_async::Write, mut reader: impl io_async::Read) {
//!    let line_buf = {
//!        const BUFSIZE: usize = 128;
//!        static STATIC_CELL: StaticCell<[u8; BUFSIZE]> = StaticCell::new();
//!        STATIC_CELL.init([0u8; BUFSIZE])
//!    };
//!    let history_buf = {
//!        const BUFSIZE: usize = 1024;
//!        static STATIC_CELL: StaticCell<[u8; BUFSIZE]> = StaticCell::new();
//!        STATIC_CELL.init([0u8; BUFSIZE])
//!    };
//!    let mut sbuf_result: heapless::String<128> = heapless::String::new();
//!    let mut sbuf_completion: heapless::String<128> = heapless::String::new();
//!    let mut sbuf = String::<128>::new();
//!    let mut cnt_completition = 0;
//!    let mut key_reader = serkey::Reader::new(reader);
//!    let config = edline::ConsoleConfig::default();
//!    let mut editor = edline::with_console(edline::tag::CharAttrMonoColor, line_buf, history_buf, writer, config);
//!    editor.set_prompt("> ");
//!    editor.begin().await;
//!    loop {
//!        let key = editor.read_key(&mut key_reader).await;
//!        if let Ok(key) = key {
//!            match editor.process_key(key).await {
//!                edline::Event::Entered => {
//!                    editor.read_result_str(&mut sbuf_result).ok();
//!                    sbuf.clear();
//!                    write!(sbuf, "{}\n", sbuf_result).ok();
//!                    editor.print(&sbuf).await;
//!                }
//!                edline::Event::ReqCompletionFirst => {
//!                    cnt_completition = 0;
//!                    sbuf_completion.clear();
//!                    write!(sbuf_completion, "{}", cnt_completition).ok();
//!                    editor.fulfill_completion(&sbuf_completion).await;
//!                }
//!                edline::Event::ReqCompletionPrev => {
//!                    cnt_completition -= 1;
//!                    sbuf_completion.clear();
//!                    write!(sbuf_completion, "{}", cnt_completition).ok();
//!                    editor.fulfill_completion(&sbuf_completion).await;
//!                }
//!                edline::Event::ReqCompletionNext => {
//!                    cnt_completition += 1;
//!                    sbuf_completion.clear();
//!                    write!(sbuf_completion, "{}", cnt_completition).ok();
//!                    editor.fulfill_completion(&sbuf_completion).await;
//!                }
//!                edline::Event::None => {}
//!            }
//!        }
//!    }
//! }
//! ```

#![no_std]

mod editor;
mod color;
mod char_attr;
mod round_buffer;
mod console_output;
mod graphics_output;
mod utf8_accumulator;

pub use editor::*;
pub use round_buffer::{RoundBuffer, RoundBufferMarker, WrappedRoundBuffer};
pub use color::Color;
