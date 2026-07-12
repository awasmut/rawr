pub mod model {
    use std::path::Path;
    use std::fs::File;
    use std::io::{Error as IoError, BufReader, BufRead};
    use std::num::{ParseFloatError, ParseIntError};


    #[derive(Debug)]
    pub enum Error {
        Io(IoError),
        ParseFloat(ParseFloatError),
        ParseInt(ParseIntError),
        InvalidVertex,
    }

    impl From<IoError> for Error {
        fn from(error: IoError) -> Self{
            Error::Io(error)
        }
    }

    impl From<ParseFloatError> for Error {
        fn from(error: ParseFloatError) -> Self{
            Error::ParseFloat(error)
        }
    }

    impl From<ParseIntError> for Error {
        fn from(error: ParseIntError) -> Self{
            Error::ParseInt(error)
        }
    }

    pub struct Vertex {
        pub x: f32,
        pub y: f32,
        pub z: f32
    }

    impl Vertex {
        fn from_vec(vec: Vec<f32>) -> Result<Vertex, Error> {
            if vec.len() != 3 { 
                Error::InvalidVertex;
            }

            let vertex: Vertex = Vertex{x: vec[0], y: vec[1], z: vec[2]};
            Ok(vertex)
        }
    }

    pub struct WavefrontObj {
        pub vertices: Vec<Vertex>,
        pub faces: Vec<u32>
    }

    impl WavefrontObj {
        pub fn load(path: &Path) -> Result<WavefrontObj, Error> {
            let file = File::open(path)?;
            let reader = BufReader::new(file);

            let mut vertices: Vec<Vertex> = Vec::new();
            let mut faces: Vec<u32> = Vec::new();

            for line in reader.lines() {
                let line = line?;

                let mut items = line.split_whitespace();

                match items.next() {
                    Some("v") => {
                        let vec: Result<Vec<f32>, _> = items.map(|x| x.parse::<f32>()).collect();
                        let vec = vec?;                        
                        let vertex: Vertex = Vertex::from_vec(vec)?;
                        vertices.push(vertex);
                    },
                    Some("f") => {
                        let vec: Result<Vec<u32>, _> = items.map(|x| x.split_once('/').expect("Number before /").0.parse::<u32>()).collect();
                        let vec = vec?;
                        let vec = vec.iter().map(|x| x - 1);

                        faces.extend(vec);
                    },
                    _ => {}
                }
            }

        Ok(WavefrontObj{vertices: vertices, faces: faces})
        }
    }
}