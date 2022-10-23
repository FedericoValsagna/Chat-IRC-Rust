pub fn get_space_index(line: &str) -> usize {
    let bytes = line.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }
    0
}

pub fn command_from_line(line: &str, index: usize) -> String {
    line[0..index].to_string()
}

pub fn value_from_line(line: &str, index: usize) -> String {
    line[index + 1..].to_string()
}
