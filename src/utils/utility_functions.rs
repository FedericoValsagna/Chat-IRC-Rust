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

#[cfg(test)]
mod utils_tests {
    use crate::utils::utility_functions::{command_from_line, get_space_index, value_from_line};

    #[test]
    fn space_index_from_stdin_line() {
        let i = get_space_index("PASS secret_password");

        assert_eq!(i, 4);
    }

    #[test]
    fn password_from_stdin_line() {
        let cmd = command_from_line("PASS secret_password", 4);

        assert_eq!(cmd, "PASS");
    }

    #[test]
    fn value_from_stdin_line() {
        let value = value_from_line("PASS secret_password", 4);

        assert_eq!(value, "secret_password");
    }
}
