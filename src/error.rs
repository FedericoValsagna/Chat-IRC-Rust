use std::fmt;

pub struct Error {
    pub name: String,
    pub message: String,
}


// A unique format for dubugging output
impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "{}", self.message)
    }
}
