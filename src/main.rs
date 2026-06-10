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

const BLUE: TGAColor = TGAColor {
    bgra: [255, 128, 64, 255],
    bytes_per_pixel: 4,
};

const YELLOW: TGAColor = TGAColor {
    bgra: [0, 200, 255, 255],
    bytes_per_pixel: 4,
};

fn line(
    ax: u32,
    ay: u32,
    bx: u32,
    by: u32,
    framebuffer: &mut TGAImage,
    color: &TGAColor,
) -> Result<(), std::io::Error> {
    let mut t: f32 = 0.0;
    while t < 1.0 {
        let ax = ax as f32;
        let ay = ay as f32;
        let bx = bx as f32;
        let by = by as f32;

        let x: u32 = (ax + t * (bx - ax)).round() as u32;
        let y: u32 = (ay + t * (by - ay)).round() as u32;

        framebuffer.set(x, y, color);

        t += 0.02;
    }

    Ok(())
}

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

    line(ax, ay, bx, by, &mut framebuffer, &BLUE)?;
    line(cx, cy, bx, by, &mut framebuffer, &GREEN)?;
    line(cx, cy, ax, ay, &mut framebuffer, &YELLOW)?;
    line(ax, ay, cx, cy, &mut framebuffer, &RED)?;

    framebuffer.set(ax, ay, &WHITE);
    framebuffer.set(bx, by, &WHITE);
    framebuffer.set(cx, cy, &WHITE);

    framebuffer.write_tga_file("framebuffer.tga", true, true)?;

    Ok(())
}
