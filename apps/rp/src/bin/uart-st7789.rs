//! Test appllication for edline on Raspberry Pi Pico with UART and TFT LCD.
//!
//! ## Pin Assignment
//! | Raspberry Pi Pico | Function |
//! |------------------|----------|
//! | GPIO0            | UART TX  |
//! | GPIO1            | UART RX  |
//! | GPIO6            | TFT LCD RESET |
//! | GPIO7            | TFT LCD DC |
//! | GPIO8            | TFT LCD CS |
//! | GPIO9            | TFT LCD BL |
//! | GPIO10           | TFT LCD CLK |
//! | GPIO11           | TFT LCD MOSI |
//! | GPIO14           | I2C SDA |
//! | GPIO15           | I2C SCL |
#![no_std]
#![no_main]

mod emb {
    pub use embassy_executor as executor;
    pub use embassy_time as time;
}

use rp_uart_display::board_rp;
use embedded_graphics as eg;
use static_cell::StaticCell;

#[emb::executor::main]
async fn main(_spawner: emb::executor::Spawner) {
    use mipidsi::options as opts;
    let board = board_rp::with_mipidsi::<1, _>(mipidsi::models::ST7789, (240, 320),
        opts::Orientation::new().rotate(opts::Rotation::Deg180),
        opts::ColorOrder::Rgb, opts::ColorInversion::Inverted);
    let mut terminal = {
        let line_buf = {
            static CELL: StaticCell<[u8; 128]> = StaticCell::new();
            CELL.init([0; 128])
        };
        let history_buf = {
            static CELL: StaticCell<[u8; 1024]> = StaticCell::new();
            CELL.init([0; 1024])
        };
        let rollback_buf = {
            static CELL: StaticCell<[u8; 1024]> = StaticCell::new();
            CELL.init([0; 1024])
        };
        let config = edline::GraphicsConfig::default()
            .font(&eg::mono_font::ascii::FONT_6X12)
            .text_color(From::from(eg::pixelcolor::Rgb888::new(255, 255, 255)))
            .background_color(From::from(eg::pixelcolor::Rgb888::new(0, 0, 128)))
            .ht_cursor(2);
        edline::with_graphics(edline::tag::CharAttrMonoColor,
            line_buf, history_buf, rollback_buf, board.display, config, emb::time::Delay, |_| {})
    };
    let key_reader = serkey::Reader::new(board.uart_rx);
    terminal.set_prompt(">");
    edline::simple_task(terminal, key_reader, false).await;
}
