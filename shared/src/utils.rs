//! Utility functions for string manipulation and formatting.

/// Normalizes a string by converting to lowercase and removing whitespace.
pub fn normalize_string(input: &str) -> String {
    input.trim().to_lowercase().replace(' ', "")
}

/// Converts German umlauts and special characters to ASCII equivalents.
///
/// This is useful for generating usernames from names with umlauts.
pub fn remove_umlauts(input: &str) -> String {
    input
        .replace('ü', "ue")
        .replace('ö', "oe")
        .replace('ä', "ae")
        .replace('Ü', "UE")
        .replace('Ö', "OE")
        .replace('Ä', "AE")
        .replace('ß', "ss")
        .replace('é', "e")
        .replace('É', "E")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_string_basic() {
        assert_eq!(normalize_string("Hello"), "hello");
    }

    #[test]
    fn test_normalize_string_with_spaces() {
        assert_eq!(normalize_string("  Hello World  "), "helloworld");
    }

    #[test]
    fn test_normalize_string_empty() {
        assert_eq!(normalize_string(""), "");
    }

    #[test]
    fn test_remove_umlauts_lowercase() {
        let result = remove_umlauts("jürgen müller");
        assert_eq!(result, "juergen mueller");
    }

    #[test]
    fn test_remove_umlauts_uppercase() {
        let result = remove_umlauts("JÜRGEN MÜLLER");
        assert_eq!(result, "JUERGEN MUELLER");
    }

    #[test]
    fn test_remove_umlauts_mixed() {
        let result = remove_umlauts("Björn Größer Weiß");
        assert_eq!(result, "Bjoern Groesser Weiss");
    }

    #[test]
    fn test_remove_umlauts_no_umlauts() {
        let result = remove_umlauts("John Smith");
        assert_eq!(result, "John Smith");
    }

    #[test]
    fn test_remove_umlauts_eszett() {
        let result = remove_umlauts("Straße");
        assert_eq!(result, "Strasse");
    }

    #[test]
    fn test_remove_umlauts_french_accent() {
        let result = remove_umlauts("Renée");
        assert_eq!(result, "Renee");
    }
}
