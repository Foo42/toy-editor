use std::io::Error as IOError;
use std::path::{Path, PathBuf};
use std::{env, fs};

struct OpenFile {
    path: PathBuf,
    content: String,
}
impl OpenFile {
    fn load(path: PathBuf) -> Result<OpenFile, IOError> {
        let content = fs::read_to_string(&path)?;
        Ok(OpenFile { path, content })
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let path = args.get(1).map(Path::new).expect("File path required");
    println!("Opening {path:?}");
    let opened = OpenFile::load(path.to_owned()).expect("Error opening file");
    println!("{}", opened.content);
}
