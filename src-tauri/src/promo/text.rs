/// Lower case without Polish diacritics, so "Żółty" and "zolty" compare equal.
pub fn fold(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'ą' | 'á' | 'à' | 'â' | 'ä' => 'a',
            'ć' | 'ç' => 'c',
            'ę' | 'é' | 'è' | 'ê' | 'ë' => 'e',
            'ł' => 'l',
            'ń' | 'ñ' => 'n',
            'ó' | 'ö' | 'ô' => 'o',
            'ś' => 's',
            'ü' | 'û' => 'u',
            'ź' | 'ż' | 'ž' => 'z',
            other => other,
        })
        .collect()
}

/// Folded words of a text, split at anything that is not a letter or digit.
pub fn words(value: &str) -> Vec<String> {
    fold(value).split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).map(str::to_string).collect()
}

/// Pack sizes written in a text, in grams or millilitres: "1,5 l" is 1500.
pub fn amounts(value: &str) -> Vec<f64> {
    let folded: Vec<char> = fold(value).chars().collect();
    let mut found = Vec::new();
    let mut index = 0;
    while index < folded.len() {
        if !folded[index].is_ascii_digit() {
            index += 1;
            continue;
        }
        let mut number = String::new();
        while index < folded.len() && (folded[index].is_ascii_digit() || matches!(folded[index], ',' | '.')) {
            number.push(if folded[index] == ',' { '.' } else { folded[index] });
            index += 1;
        }
        let unit: String =
            folded[index..].iter().skip_while(|c| **c == ' ').take_while(|c| c.is_alphabetic()).collect();
        let scale = match unit.as_str() {
            "g" | "ml" => 1.0,
            "kg" | "l" => 1000.0,
            _ => continue,
        };
        if let Ok(parsed) = number.trim_end_matches('.').parse::<f64>() {
            found.push(parsed * scale);
        }
    }
    found
}
