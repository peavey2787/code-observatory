#![no_main]

use libfuzzer_sys::fuzz_target;
use observatory_domain::LanguageKind;

fuzz_target!(|data: &[u8]| {
    let Some((&selector, body)) = data.split_first() else {
        return;
    };
    let language = match selector % 7 {
        0 => LanguageKind::Rust,
        1 => LanguageKind::Python,
        2 => LanguageKind::JavaScript,
        3 => LanguageKind::TypeScript,
        4 => LanguageKind::Go,
        5 => LanguageKind::Cpp,
        _ => LanguageKind::CSharp,
    };
    let source = String::from_utf8_lossy(body);
    let _ = observatory_languages::parse_source(language, &source);
});
