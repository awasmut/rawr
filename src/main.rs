mod tgaimage;

use std::mem;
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
    mut ax: i32,
    mut ay: i32,
    mut bx: i32,
    mut by: i32,
    framebuffer: &mut TGAImage,
    color: &TGAColor,
) -> Result<(), std::io::Error> {
    /*
     * First attempt, the simplest approach [Barycentric coordinates]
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
    */
    /* Second attempt, sample around x, i.e. t(x) = (x - ax) / (bx - ax)
    let mut x: u32 = ax as u32;
    while x <= bx as u32 {
        let t: f32 = (x - ax) as f32 / (bx - ax) as f32;
        let y: u32 = ((ay + (by - ay)) as f32 * t) as u32;

        framebuffer.set(x, y, color);

        x += 1;
    }
    */

    let steep = (ax - bx).abs() < (ay - by).abs();
    if steep {
        mem::swap(&mut ax, &mut ay);
        mem::swap(&mut bx, &mut by);
    }
    if ax > bx {
        std::mem::swap(&mut ax, &mut bx);
        std::mem::swap(&mut ay, &mut by);
    }

    for x in ax..bx + 1 {
        let t = (x - ax) as f32 / (bx - ax) as f32;
        let y: i32 = (ay as f32 + (by - ay) as f32 * t) as i32;
        if steep {
            framebuffer.set(y as u32, x as u32, color);
        } else {
            framebuffer.set(x as u32, y as u32, color);
        }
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

    let ax: i32 = 7;
    let ay: i32 = 3;

    let bx: i32 = 12;
    let by: i32 = 37;

    let cx: i32 = 62;
    let cy: i32 = 53;

    line(ax, ay, bx, by, &mut framebuffer, &BLUE)?;
    line(cx, cy, bx, by, &mut framebuffer, &GREEN)?;
    line(cx, cy, ax, ay, &mut framebuffer, &YELLOW)?;
    line(ax, ay, cx, cy, &mut framebuffer, &RED)?;

    framebuffer.set(ax as u32, ay as u32, &WHITE);
    framebuffer.set(bx as u32, by as u32, &WHITE);
    framebuffer.set(cx as u32, cy as u32, &WHITE);

    framebuffer.write_tga_file("framebuffer.tga", true, true)?;

    Ok(())
}
