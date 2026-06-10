mod tgaimage;

use tgaimage::tga::{TGAColor, TGAImage};

const WHITE: TGAColor = TGAColor {
    bgra: [255; 4],
    bytes_per_pixel: 4,
};

const RED: TGAColor = TGAColor {
    bgra: [0, 0, 255, 255],
    bytes_per_pixel: 4,
};

const GREEN: TGAColor = TGAColor {
    bgra: [0, 255, 0, 255],
    bytes_per_pixel: 4,
};

fn main() -> Result<(), std::io::Error> {
    let width = 64;
    let height = 64;

    let mut framebuffer = TGAImage {
        bytes_per_pixel: 3,
        width: width,
        height: height,
        data: vec![0; (width * height * 3) as usize],
    };

    let ax = 7;
    let ay = 3;

    let bx = 12;
    let by = 37;

    let cx = 62;
    let cy = 53;

    framebuffer.set(ax, ay, &WHITE);
    framebuffer.set(bx, by, &WHITE);
    framebuffer.set(cx, cy, &WHITE);

    framebuffer.write_tga_file("framebuffer.tga", false, false)?;

    Ok(())
}
