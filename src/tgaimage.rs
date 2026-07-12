pub mod tga {
    use std::fs::File;
    use std::io::{Error, Write};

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

    impl TGAHeader {
        fn write(&self, out: &mut impl Write) -> std::io::Result<()> {
            out.write_all(&[self.id_length])?;
            out.write_all(&[self.color_map_type])?;
            out.write_all(&[self.data_type_code])?;
            out.write_all(&self.color_map_origin.to_le_bytes())?;
            out.write_all(&self.color_map_length.to_le_bytes())?;
            out.write_all(&[self.color_map_depth])?;
            out.write_all(&self.x_origin.to_le_bytes())?;
            out.write_all(&self.y_origin.to_le_bytes())?;
            out.write_all(&self.width.to_le_bytes())?;
            out.write_all(&self.height.to_le_bytes())?;
            out.write_all(&[self.bits_per_pixel])?;
            out.write_all(&self.image_descriptor.to_le_bytes())?;
            Ok(())
        }
    }

    pub struct TGAColor {
        pub bgra: [u8; 4],
        pub bytes_per_pixel: u8,
    }

    pub enum Format {
        GRAYSCALE,
        RGB,
        RGBA,
    }

    pub struct TGAImage {
        pub bytes_per_pixel: u8,
        pub width: u32,
        pub height: u32,
        pub data: Vec<u8>,
    }

    impl TGAImage {
        //pub fn read_tga_file(self, filename: &str) -> Result<(), ()> {}
        //fn load_rle_data(self)

        fn unload_rle_data(&self, out: &mut impl Write) -> Result<(), std::io::Error> {
            const MAX_CHUNK_LENGTH: u8 = 128;
            let num_pixels: usize = (self.width * self.height) as usize;
            let mut current_pixel: usize = 0;
            while current_pixel < num_pixels {
                let chunk_start = current_pixel * (self.bytes_per_pixel as usize);
                let mut current_byte = current_pixel * (self.bytes_per_pixel as usize);
                let mut run_length: u8 = 1;
                let mut raw = true;

                while current_pixel + (run_length as usize) < num_pixels
                    && run_length < MAX_CHUNK_LENGTH
                {
                    let mut succ_eq = true;

                    let mut i: usize = 0;
                    while succ_eq && i < self.bytes_per_pixel as usize {
                        succ_eq = self.data[current_byte + i]
                            == self.data[current_byte + i + self.bytes_per_pixel as usize];

                        i += 1;
                    }

                    current_byte += self.bytes_per_pixel as usize;
                    if run_length == 1 {
                        raw = !succ_eq;
                    }
                    if raw && succ_eq {
                        run_length -= 1;
                        break;
                    }
                    if !raw && !succ_eq {
                        break;
                    }
                    run_length += 1;
                }
                current_pixel += run_length as usize;

                //out.put(raw ? run_length-1 : run_length+127);
                //if (!out.good()) return false;
                if raw {
                    out.write_all(&vec![run_length - 1])?;
                } else {
                    out.write_all(&vec![run_length + 127])?;
                }

                let byte_size = if raw {
                    (run_length * self.bytes_per_pixel) as usize
                } else {
                    self.bytes_per_pixel as usize
                };
                out.write_all(&self.data[chunk_start..(chunk_start + byte_size)])?;
                //out.write(reinterpret_cast<const char *>(data.data()+chunkstart), (raw?run_length*bpp:bpp));
                //if (!out.good()) return false;
            }
            Ok(())
        }

        pub fn write_tga_file(
            &self,
            filename: &str,
            vflip: bool,
            rle: bool,
        ) -> Result<(), std::io::Error> {
            const DEVELOPER_AREA_REF: [u8; 4] = [0, 0, 0, 0];
            const EXTENSION_AREA_REF: [u8; 4] = [0, 0, 0, 0];
            const FOOTER: [u8; 18] = [
                b'T', b'R', b'U', b'E', b'V', b'I', b'S', b'I', b'O', b'N', b'-', b'X', b'F', b'I',
                b'L', b'E', b'.', b'\0',
            ];

            let header = TGAHeader {
                id_length: 0,
                color_map_type: 0,
                data_type_code: if self.bytes_per_pixel == 8 {
                    if rle { 11 } else { 3 }
                } else {
                    if rle { 10 } else { 2 }
                },
                color_map_origin: 0,
                color_map_length: 0,
                color_map_depth: 0,
                x_origin: 0,
                y_origin: 0,
                width: self.width as u16,
                height: self.height as u16,
                bits_per_pixel: self.bytes_per_pixel * 8,
                image_descriptor: if vflip { 0x00 } else { 0x20 }, // top-left or bottom-left origin
            };

            let mut file = File::create(filename).unwrap();

            header.write(&mut file)?;

            if !rle {
                file.write_all(&self.data)?;
            } else {
                self.unload_rle_data(&mut file)?;
            }

            file.write_all(&DEVELOPER_AREA_REF)?;
            file.write_all(&EXTENSION_AREA_REF)?;
            file.write_all(&FOOTER)?;

            Ok(())
        }

        pub fn get(&self, x: u32, y: u32) -> TGAColor {
            let mut color = TGAColor {
                bgra: [0, 0, 0, 0],
                bytes_per_pixel: 0,
            };

            if self.data.len() == 0 || x >= self.width || y >= self.height {
                color
            } else {
                color.bytes_per_pixel = self.bytes_per_pixel;

                let base_index = ((x + y * self.width) * self.bytes_per_pixel as u32) as usize;
                let mut i: usize = 0;

                while i < self.bytes_per_pixel as usize {
                    color.bgra[i] = self.data[base_index + i];

                    i += 1;
                }
                color
            }
        }

        pub fn set(&mut self, x: u32, y: u32, color: &TGAColor) {
            if x >= self.width || y >= self.height {return;}
            
            let base_index = ((x + y * self.width) * self.bytes_per_pixel as u32) as usize;
            let mut i: usize = 0;

            while i < self.bytes_per_pixel as usize {
                self.data[base_index + i] = color.bgra[i];

                i += 1;
            }
        }
    }
}
