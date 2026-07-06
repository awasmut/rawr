pub mod model {
    use std::fs::File;
    use std::io::{Error, BufReader, BufRead};

    pub struct Vertex {
        pub x: f32,
        pub y: f32,
        pub z: f32
    }


    pub struct WavefrontObj {
        pub vertices: Vec<Vertex>,
        pub faces: Vec<u32>
    }

    impl WavefrontObj {
        fn load(path: &str) -> Result<WavefrontObj, Error> {
            let file = File::open(path)?;
            let mut reader = BufReader::new(file);

            let mut vertices: Vec<Vertex> = Vec::new();
            let mut faces: Vec<u32> = Vec::new();

            for line in reader.lines() {
                let line = line?;

                let mut items = line.split_whitespace();

                match items.next() {
                    Some("v") => println!("Vertex!"),
                    Some("f") => println!("Face!"),
                    _ => println!("Irrelevant!")
                }
            }

        Ok(WavefrontObj{vertices: vertices, faces: faces})
        }
    }
}