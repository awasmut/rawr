mod tgaimage;
mod model;

use std::mem;
use std::path::PathBuf;

use tgaimage::tga::{TGAColor, TGAImage};
use model::model::{Error, Vertex, WavefrontObj};
 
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

fn project(v: &Vertex, width: u32, height: u32) -> (u32, u32) {
    let x = (v.x + 1.0) * ((width/2) as f32);
    let y = (v.y + 1.0) * ((height/2) as f32);

    (x as u32, y as u32)
}

fn main() -> Result<(), Error> {
    let width = 800;
    let height = 800;

    let mut framebuffer = TGAImage {
        bytes_per_pixel: 3,
        width: width,
        height: height,
        data: vec![0; (width * height * 3) as usize],
    };

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("diablo3_pose.obj");


    let mut asset: WavefrontObj = model::model::WavefrontObj::load(&path)?;


    let mut i = 0;
    while i < asset.faces.len() {
        let face0 = asset.faces[i + 0] as usize;
        let face1 = asset.faces[i + 1] as usize;
        let face2 = asset.faces[i + 2] as usize;

        let a = project(&asset.vertices[face0], width, height);
        let b = project(&asset.vertices[face1], width, height);
        let c = project(&asset.vertices[face2], width, height);

        line(
            a.0 as i32,
            a.1 as i32,
            b.0 as i32,
            b.1 as i32,
            &mut framebuffer, &RED);

        line(
            b.0 as i32,
            b.1 as i32,
            c.0 as i32,
            c.1 as i32,
            &mut framebuffer, &RED);
        
        line(
            c.0 as i32,
            c.1 as i32, 
            a.0 as i32,
            a.1 as i32,
            &mut framebuffer,
            &RED);

        i += 3;
    }

    i = 0;
    while i < asset.vertices.len() {
        let v = project(&asset.vertices[i], width, height);
        framebuffer.set(v.0, v.1, &WHITE);
        i += 1;
    }

    framebuffer.write_tga_file("framebuffer.tga", true, true);

    Ok(())
}