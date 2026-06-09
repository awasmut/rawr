use std::fs::File;
use std::io::{self, Write};

pub struct TGAHeader {
    id_length: u8,
    color_map_type: u8,
    data_type_code: u8,
    color_map_origin: u16,
    color_map_length: u16,
    color_map_depth: u8,
    x_origin: u16,
    y_origin: u16,
    width: u16,
    height: u16,
    bits_per_pixel: u8,
    image_descriptor: u8,
}

pub struct TGAColor {
    bgra: [u8; 4],
    bytes_per_pixel: u8,
}

pub enum Format {
    GRAYSCALE,
    RGB,
    RGBA,
}

pub struct TGAImage {
    bytes_per_pixel: u8,
    width: u32,
    height: u32,
    data: Vec<u8>,
}

impl TGAImage {
    fn read_tga_file(mut self, filename: &str) -> io::Result<()> {
        // TODO
        Ok(())
    }
    fn write_tga_file(&self, filename: &str, vflip: bool, rle: bool) -> io::Result<()> {
        const DEVELOPER_AREA_REF: [u8; 4] = [0, 0, 0, 0];
        const EXTENSION_AREA_REF: [u8; 4] = [0, 0, 0, 0];
        const FOOTER: [u8; 18] = [
            b'T', b'R', b'U', b'E', b'V', b'I', b'S', b'I', b'O', b'N', b'-', b'X', b'F', b'I',
            b'L', b'E', b'.', b'\0',
        ];

        let mut file = File::create(filename).unwrap();

        let mut header = TGAHeader {
            id_length: 0,
            color_map_type: 0,
            data_type_code: 0,
            color_map_origin: 0,
            color_map_length: 0,
            color_map_depth: 0,
            x_origin: 0,
            y_origin: 0,
            width: self.width as u16,
            height: self.height as u16,
            bits_per_pixel: self.bytes_per_pixel / 8,
            image_descriptor: if vflip { 0x00 } else { 0x20 }, // top-left or bottom-left origin
        };

        // TODO

        Ok(())
    }
    fn get(&self, x: u16, y: u16) -> TGAColor {
        let x = x as u32;
        let y = y as u32;
        let mut color = TGAColor {
            bgra: [0, 0, 0, 0],
            bytes_per_pixel: 0,
        };

        if self.data.len() == 0 || x >= self.width || y >= self.height {
            return color;
        } else {
            color.bytes_per_pixel = self.bytes_per_pixel;

            let base_index = ((x + y * self.width) * self.bytes_per_pixel as u32) as usize;
            let mut i: usize = 0;

            while i < self.bytes_per_pixel as usize {
                color.bgra[i] = self.data[base_index + i];

                i += 1;
            }
            return color;
        }
    }
}
