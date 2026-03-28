/// Convert a string to uppercase following Greek typographic conventions:
/// accented and diaeresis-marked characters lose their diacritics when
/// capitalised (e.g. "ά" → "Α", not "Ά").  Non-Greek characters are
/// uppercased normally via `char::to_uppercase`.
pub fn to_display_uppercase(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let upper = match c {
            // Lowercase with tonos (acute accent) → plain uppercase
            'ά' => 'Α', 'έ' => 'Ε', 'ή' => 'Η', 'ί' => 'Ι',
            'ό' => 'Ο', 'ύ' => 'Υ', 'ώ' => 'Ω',
            // Lowercase with diaeresis (dialytika) → plain uppercase
            'ϊ' => 'Ι', 'ϋ' => 'Υ',
            // Lowercase with diaeresis + tonos → plain uppercase
            'ΐ' => 'Ι', 'ΰ' => 'Υ',
            // Precomposed uppercase with tonos → plain uppercase
            'Ά' => 'Α', 'Έ' => 'Ε', 'Ή' => 'Η', 'Ί' => 'Ι',
            'Ό' => 'Ο', 'Ύ' => 'Υ', 'Ώ' => 'Ω',
            // Uppercase with diaeresis → plain uppercase
            'Ϊ' => 'Ι', 'Ϋ' => 'Υ',
            // Everything else: standard Unicode uppercase
            other => {
                for ch in other.to_uppercase() {
                    out.push(ch);
                }
                continue;
            }
        };
        out.push(upper);
    }
    out
}
