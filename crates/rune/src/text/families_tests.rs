//! Installed families behind the slots, by name.
use super::*;

/// An installed family with a face of its own for regular, bold, italic and bold italic.
fn installed_family() -> Option<String> {
    let out = std::process::Command::new("fc-list").arg("--format=%{family[0]}\t%{style[0]}\n").output().ok()?;
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut styles: std::collections::BTreeMap<&str, std::collections::BTreeSet<&str>> = Default::default();
    for (family, style) in out.lines().filter_map(|line| line.split_once('\t')) {
        styles.entry(family).or_default().insert(style);
    }
    let whole = |styles: &std::collections::BTreeSet<&str>| ["Regular", "Bold", "Italic", "Bold Italic"].iter().all(|s| styles.contains(s));
    styles.iter().find(|(family, styles)| !matches!(**family, "Inter" | "IBM Plex Mono") && whole(styles)).map(|(family, _)| (*family).to_owned())
}

fn measured(text: &mut TextSystem, style: TextStyle) -> f32 {
    text.layout_rich("Hamburgefonstiv 0123", &[], style, 1.0, None).full_width()
}

#[test]
fn a_slot_naming_an_installed_family_draws_its_own_bold_and_italic() {
    let Some(family) = installed_family() else { return eprintln!("skipped: fontconfig lists no family with four faces") };
    let _g = with_families("Inter", "Inter");
    let quoted = format!("\"{family}\", Inter");
    let mut text = TextSystem::new(&[], (&quoted, &quoted));
    let mut faces = Vec::new();
    for slot in [Family::Sans, Family::Mono] {
        for (weight, italic) in [(400.0, false), (700.0, false), (400.0, true), (700.0, true)] {
            let font = text.primary_font(slot, weight, italic).expect("a face");
            assert!(!font.synthesis.any(), "{family} {weight} italic {italic} is a real face");
            faces.push((font.blob.id(), font.index));
        }
    }
    assert_eq!(faces[..4], faces[4..], "both slots hold the family");
    faces.truncate(4);
    faces.sort_unstable();
    faces.dedup();
    assert_eq!(faces.len(), 4, "{family} draws four different faces");
}

#[test]
fn switching_to_an_installed_family_measures_like_launching_in_it() {
    let Some(family) = installed_family() else { return eprintln!("skipped: fontconfig lists no family with four faces") };
    let _g = with_families("Inter", "Inter");
    let quoted = format!("\"{family}\", Inter");
    let styles = [400.0, 700.0].map(|weight| TextStyle::new(14.0, weight));
    let mut launched = TextSystem::new(&[], (&quoted, "Inter"));
    let fresh = styles.map(|style| measured(&mut launched, style));
    let mut text = TextSystem::default();
    let inter = styles.map(|style| measured(&mut text, style));
    assert!(text.set_families(&quoted, "Inter"));
    assert_eq!(styles.map(|style| measured(&mut text, style)), fresh);
    assert_ne!(fresh, inter, "{family} measures apart from Inter");
    assert_eq!(styles.map(|style| advance("Hamburgefonstiv 0123", style)), fresh, "measure follows");
}

#[test]
fn a_bitmap_family_falls_back_to_the_next_in_the_list() {
    let out = std::process::Command::new("fc-list").args([":outline=False:color=False", "--format=%{family[0]}\t%{file}\n"]).output();
    let listed = out.map(|out| String::from_utf8_lossy(&out.stdout).into_owned()).unwrap_or_default();
    let opentype = |file: &str| [".otb", ".ttf", ".otf"].iter().any(|ext| file.ends_with(ext));
    let Some((family, _)) = listed.lines().filter_map(|line| line.split_once('\t')).find(|(_, file)| opentype(file)) else {
        return eprintln!("skipped: fontconfig lists no OpenType bitmap family");
    };
    let _g = with_families("Inter", "Inter");
    let quoted = format!("\"{family}\", Inter");
    let mut text = TextSystem::new(&[], (&quoted, &quoted));
    let mut inter = TextSystem::default();
    for style in [TextStyle::new(14.0, 400.0), TextStyle::new(14.0, 400.0).mono()] {
        assert_eq!(measured(&mut text, style), measured(&mut inter, style), "{family} has no outlines to draw");
    }
}
