mod gallery;
use std::io::{self, ErrorKind};
fn main() -> io::Result<()> {
    let number = std::env::args()
        .nth(1)
        .map(|s| s.parse::<u8>())
        .transpose()
        .map_err(|e| io::Error::new(ErrorKind::InvalidInput, e))?;
    let mut gallery =
        gallery::Gallery::new(number).map_err(|e| io::Error::new(ErrorKind::InvalidInput, e))?;
    tuiframework::terminal::run(&mut gallery)
}
