//! Textes de Rusty BSSH.
//!
//! Le chargement (packs intégrés, copie locale, mise à jour depuis GitHub, repli sur la
//! version intégrée puis sur l'anglais) est fait par `rusty_core::lang` (charte Rusty
//! Suite, section 05). Les écrans lisent les textes par clé, comme dans les autres
//! programmes de la suite : `lang.t("section.cle")` ; le test `keys_used_in_code_exist`
//! vérifie que chaque clé écrite dans le code existe en anglais.
use std::path::Path;

/// Langue du kit (couches : anglais intégré, langue choisie, copie locale).
pub type Lang = rusty_core::Lang;

/// Packs de langue intégrés au binaire (nom de fichier historique pour l'anglais).
pub const PACKS: rusty_core::lang::Packs = &[
    ("EN_en", include_str!("../lang/EN_en.default.toml")),
    ("FR_fr", include_str!("../lang/FR_fr.toml")),
    ("CH_fr", include_str!("../lang/CH_fr.toml")),
    ("DE_de", include_str!("../lang/DE_de.toml")),
    ("CH_de", include_str!("../lang/CH_de.toml")),
    ("IT_it", include_str!("../lang/IT_it.toml")),
    ("CH_it", include_str!("../lang/CH_it.toml")),
];

// ─── Mise en forme ────────────────────────────────────────────────────────────

/// Insère la valeur `n` dans un patron comme `"{n} éléments"`.
pub fn fmt_n(pattern: &str, n: usize) -> String {
    pattern.replace("{n}", &n.to_string())
}

/// Insère un nom dans un patron comme `"Renommé en «{name}»"`.
pub fn fmt_name(pattern: &str, name: &str) -> String {
    pattern.replace("{name}", name)
}

/// Remplace plusieurs marqueurs `{nom}` d'un patron (ex. `[("host", "srv")]`).
pub fn fmt(pattern: &str, args: &[(&str, &str)]) -> String {
    args.iter().fold(pattern.to_string(), |acc, (name, value)| acc.replace(&format!("{{{name}}}"), value))
}

/// Textes calculés propres à Rusty BSSH.
pub trait LangExt {
    /// Taille lisible avec les unités de la langue active (`size.units` = "B,KB,MB,GB").
    /// Point unique de formatage : terminal (transfert) et explorateur SFTP.
    fn format_size(&self, bytes: u64) -> String;
    /// Libellé d'un préréglage de police (identifiants de `terminal::FONT_PRESETS`).
    fn font_preset_label(&self, id: &str) -> String;
    /// Libellé d'une méthode d'authentification (listes déroulantes des dialogues).
    fn auth_method(&self, method: &crate::config::AuthMethod) -> String;
}

impl LangExt for Lang {
    fn format_size(&self, bytes: u64) -> String {
        let units_text = self.t("size.units");
        let units: Vec<&str> = units_text.split(',').map(str::trim).collect();
        let unit = |i: usize| units.get(i).copied().unwrap_or("?");
        const K: f64 = 1024.0;
        let b = bytes as f64;
        if b < K {
            format!("{bytes} {}", unit(0))
        } else if b < K * K {
            format!("{:.1} {}", b / K, unit(1))
        } else if b < K * K * K {
            format!("{:.1} {}", b / (K * K), unit(2))
        } else {
            format!("{:.2} {}", b / (K * K * K), unit(3))
        }
    }

    fn font_preset_label(&self, id: &str) -> String {
        let key = match id {
            "tiny" | "small" | "comfortable" | "large" | "huge" => format!("font.preset_{id}"),
            _ => "font.preset_normal".to_string(),
        };
        self.t(&key)
    }

    fn auth_method(&self, method: &crate::config::AuthMethod) -> String {
        use crate::config::AuthMethod;
        match method {
            AuthMethod::Password => self.t("dlg.auth_password"),
            AuthMethod::Agent => self.t("dlg.auth_agent"),
            AuthMethod::PublicKey { identity_file } => self.tf("auth.key_label", &[("path", identity_file)]),
        }
    }
}

// ─── Chargement ───────────────────────────────────────────────────────────────

/// Charge la langue `chosen` (stem, vide = langue du système), textes communs `[kit]`
/// compris.
pub fn load_lang(work_dir: &Path, chosen: &str) -> Lang {
    rusty_core::Lang::load(PACKS, work_dir, chosen)
}

/// Ancien choix de langue (`lang_chosen.txt`) repris comme stem.
pub fn legacy_choice(work_dir: &Path) -> Option<String> {
    let name = std::fs::read_to_string(work_dir.join("lang_chosen.txt")).ok()?;
    let name = name.trim();
    let stem = name.strip_suffix(".toml").unwrap_or(name);
    let stem = stem.strip_suffix(".default").unwrap_or(stem);
    (!stem.is_empty()).then(|| stem.to_string())
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn load(stem: &str) -> Lang {
        load_lang(&std::env::temp_dir().join("rusty_bssh_lang_test"), stem)
    }

    /// Toutes les langues intégrées ont exactement les clés de l'anglais.
    #[test]
    fn all_languages_have_same_keys() {
        assert_eq!(rusty_core::lang::check_packs(PACKS), Vec::<String>::new());
    }

    /// CH_de s'écrit avec « ss » (pas de ß en Suisse).
    #[test]
    fn swiss_german_has_no_eszett() {
        let ch_de = PACKS.iter().find(|(s, _)| *s == "CH_de").unwrap().1;
        assert!(!ch_de.contains('ß'));
    }

    /// Chaque langue est traduite (pas l'anglais recopié).
    #[test]
    fn every_language_is_translated() {
        assert_eq!(load("FR_fr").t("btn.delete"), "Supprimer");
        assert_ne!(load("DE_de").t("btn.delete"), load("EN_en").t("btn.delete"));
    }

    /// Chaque clé de traduction écrite dans le code existe en anglais.
    #[test]
    fn keys_used_in_code_exist() {
        let lang = load("EN_en");
        let reference: BTreeSet<&String> = lang.keys().collect();
        let sections: BTreeSet<&str> = reference.iter().filter_map(|k| k.split_once('.').map(|(s, _)| s)).collect();
        let mut missing = Vec::new();
        let mut stack = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap();
                for lit in text.split('"').skip(1).step_by(2) {
                    let is_key = lit.contains('.')
                        && lit.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
                        && sections.contains(lit.split('.').next().unwrap())
                        && !lit.ends_with('.')
                        && !matches!(lit.rsplit('.').next(), Some("json" | "toml" | "md" | "exe" | "log" | "txt" | "rs" | "key" | "pub"));
                    if is_key && !lang.has(lit) {
                        missing.push(format!("{}: {lit}", path.display()));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "clés absentes de l'anglais : {missing:#?}");
    }

    /// Un pack local incomplet garde les traductions intégrées de sa langue.
    #[test]
    fn local_layer_keeps_bundled_translations() {
        let dir = std::env::temp_dir().join("rusty_bssh_lang_local");
        std::fs::create_dir_all(dir.join("lang")).unwrap();
        std::fs::write(rusty_core::lang::local_file(&dir, "FR_fr"), "[dlg]\nsave_btn = \"Perso\"\n").unwrap();
        let lang = load_lang(&dir, "FR_fr");
        assert_eq!(lang.t("dlg.save_btn"), "Perso");
        assert_eq!(lang.t("btn.delete"), "Supprimer");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn format_size_uses_language_units() {
        let fr = load("FR_fr");
        assert_eq!(fr.format_size(512), "512 o");
        assert_eq!(fr.format_size(2048), "2.0 Ko");
        assert_eq!(load("EN_en").format_size(3 * 1024 * 1024), "3.0 MB");
    }

    #[test]
    fn fmt_replaces_named_markers() {
        assert_eq!(fmt("{a}-{b}-{a}", &[("a", "1"), ("b", "2")]), "1-2-1");
    }

    #[test]
    fn legacy_choice_strips_extensions() {
        let dir = std::env::temp_dir().join("rusty_bssh_lang_legacy");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("lang_chosen.txt"), "CH_fr\n").unwrap();
        assert_eq!(legacy_choice(&dir).as_deref(), Some("CH_fr"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
