//! 已安装字体判断：默认是 Windows 11 自带字体，可用 `fingerprint.profile.fonts.installed` 整体替换。

/// Windows 11 默认安装的字体族。
const WINDOWS_FONTS: &[&str] = &[
    "Arial", "Arial Black", "Bahnschrift", "Calibri", "Calibri Light", "Cambria", "Cambria Math", "Candara", "Candara Light", "Comic Sans MS", "Consolas", "Constantia", "Corbel", "Corbel Light",
    "Courier New", "Ebrima", "Franklin Gothic Medium", "Gabriola", "Gadugi", "Georgia", "HoloLens MDL2 Assets", "Impact", "Ink Free", "Javanese Text", "Leelawadee UI", "Leelawadee UI Semilight",
    "Lucida Console", "Lucida Sans Unicode", "Malgun Gothic", "Malgun Gothic Semilight", "Marlett", "Microsoft Himalaya", "Microsoft JhengHei", "Microsoft JhengHei Light", "Microsoft JhengHei UI", "Microsoft JhengHei UI Light",
    "Microsoft New Tai Lue", "Microsoft PhagsPa", "Microsoft Sans Serif", "Microsoft Tai Le", "Microsoft YaHei", "Microsoft YaHei Light", "Microsoft YaHei UI", "Microsoft YaHei UI Light", "Microsoft Yi Baiti",
    "MingLiU-ExtB", "MingLiU_HKSCS-ExtB", "PMingLiU-ExtB", "Mongolian Baiti", "MS Gothic", "MS PGothic", "MS UI Gothic", "MV Boli", "Myanmar Text", "Nirmala UI", "Nirmala UI Semilight", "NSimSun", "Palatino Linotype",
    "Segoe Fluent Icons", "Segoe MDL2 Assets", "Segoe Print", "Segoe Script", "Segoe UI", "Segoe UI Black", "Segoe UI Emoji", "Segoe UI Historic", "Segoe UI Light", "Segoe UI Semibold", "Segoe UI Semilight", "Segoe UI Symbol", "Segoe UI Variable",
    "SimSun", "SimSun-ExtB", "Sitka Text", "Sitka Small", "Sitka Subheading", "Sitka Heading", "Sitka Display", "Sitka Banner", "Sylfaen", "Symbol", "Tahoma", "Times New Roman", "Trebuchet MS", "Verdana", "Webdings", "Wingdings", "Yu Gothic", "Yu Gothic Light", "Yu Gothic Medium", "Yu Gothic UI",
];

/// 判断 `local()` 名称是否已安装；接受族名、带字形后缀的全名和 PostScript 名，不区分大小写。
pub(super) fn is_installed(scope: &mut v8::PinScope<'_, '_>, name: &str) -> bool {
    let configured = crate::fingerprint_profile::profile(scope).and_then(|profile| Some(profile.cap_value("fonts", "installed")?.as_array()?.iter().filter_map(|font| font.as_str().map(str::to_owned)).collect::<Vec<_>>()));
    match configured {
        Some(fonts) => fonts.iter().any(|font| matches_name(font, name)),
        None => WINDOWS_FONTS.iter().any(|font| matches_name(font, name)),
    }
}

fn matches_name(family: &str, name: &str) -> bool {
    let normalize = |text: &str| text.chars().filter(|ch| !matches!(ch, ' ' | '-')).collect::<String>().to_ascii_lowercase();
    let (family, name) = (normalize(family), normalize(name));
    ["", "regular", "bold", "italic", "bolditalic", "mt", "boldmt", "italicmt", "bolditalicmt", "psmt"].iter().any(|suffix| name.strip_prefix(family.as_str()) == Some(suffix))
}

#[cfg(test)]
mod tests {
    use super::{WINDOWS_FONTS, matches_name};

    #[test]
    fn local_names_match_families_and_faces() {
        let installed = |name: &str| WINDOWS_FONTS.iter().any(|font| matches_name(font, name));
        for name in ["Arial", "arial bold", "ArialMT", "Arial-BoldMT", "Segoe UI Bold", "Consolas"] { assert!(installed(name), "{name}"); }
        for name in ["No Such Font 123", "Arial Hebrew", "Zapfino", ""] { assert!(!installed(name), "{name}"); }
    }
}
