#![no_std]

use display_interface::AsyncWriteOnlyDataCommand;
use embedded_graphics::{
    image::{Image, ImageRaw},
    pixelcolor::BinaryColor,
    prelude::*,
};
use ssd1306::mode::BufferedGraphicsModeAsync;
use ssd1306::size::DisplaySize128x64;
use ssd1306::Ssd1306Async;

pub const WAVES: [u8; 60] = [
    0b00001110, 0b00000011, 0b10000000, 0b11100000, 0b00011011, 0b00000110, 0b11000001, 0b10110000,
    0b00110001, 0b10001100, 0b01100011, 0b00011000, 0b01100000, 0b11011000, 0b00110110, 0b00001100,
    0b11000000, 0b01110000, 0b00011100, 0b00000111, 0b00001110, 0b00000011, 0b10000000, 0b11100000,
    0b00011011, 0b00000110, 0b11000001, 0b10110000, 0b00110001, 0b10001100, 0b01100011, 0b00011000,
    0b01100000, 0b11011000, 0b00110110, 0b00001100, 0b11000000, 0b01110000, 0b00011100, 0b00000111,
    0b00001110, 0b00000011, 0b10000000, 0b11100000, 0b00011011, 0b00000110, 0b11000001, 0b10110000,
    0b00110001, 0b10001100, 0b01100011, 0b00011000, 0b01100000, 0b11011000, 0b00110110, 0b00001100,
    0b11000000, 0b01110000, 0b00011100, 0b00000111,
];

pub async fn show_waves<DI>(
    display: &mut Ssd1306Async<DI, DisplaySize128x64, BufferedGraphicsModeAsync<DisplaySize128x64>>,
) where
    DI: AsyncWriteOnlyDataCommand,
{
    let mut wave = WAVES;
    let raw_image = ImageRaw::<BinaryColor>::new(&wave, 32);
    Image::new(&raw_image, Point::zero())
        .draw(display)
        .unwrap();

    for row in wave.chunks_exact_mut(4) {
        let rotated = u32::from_be_bytes([row[0], row[1], row[2], row[3]]).rotate_right(1);
        row.copy_from_slice(&rotated.to_be_bytes());
    }
}

pub struct Waves {
    wave: [u8; 60],
    point: Point,
}

impl Waves {
    pub fn new() -> Self {
        Self { wave: WAVES, point: Point::zero() }
    }

    pub fn new_at_point(wave: [u8; 60], point: Point) -> Self {
        Self { wave, point }
    }

    pub async fn render<DI>(
        &mut self,
        display: &mut Ssd1306Async<DI, DisplaySize128x64, BufferedGraphicsModeAsync<DisplaySize128x64>>
    ) 
        where DI: AsyncWriteOnlyDataCommand  
    {
        let raw_image = ImageRaw::<BinaryColor>::new(&self.wave, 32);
        Image::new(&raw_image, self.point)
            .draw(display)
            .unwrap();

        for row in self.wave.chunks_exact_mut(4) {
            let rotated = u32::from_be_bytes([row[0], row[1], row[2], row[3]]).rotate_right(1);
            row.copy_from_slice(&rotated.to_be_bytes());
        }
    }
}

