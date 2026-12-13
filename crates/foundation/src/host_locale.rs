//! Guest locale/appearance preferences following the host
//! (Android) settings.
//!
//! Semantics (oracle: iDroid's guest-locale sync, GPL-3.0;
//! behaviour only, this is our own code):
//!
//! - `AppleLocale` comes from the FIRST entry of the host's
//!   ordered language list, never from the host "default"
//!   locale: the default can be a later language the app
//!   happens to have resources for, which would silently
//!   demote the user's first choice.
//! - `AppleLanguages` keeps the host order.
//! - 12/24-hour, dark mode, text size (nearest content-size
//!   category to the host font scale), Reduce Motion
//!   (animator scale 0) and Bold Text (positive font-weight
//!   adjustment) follow the host too.
//! - Each value is rewritten only when the host side changed
//!   since the last write (a per-field stamp of the last
//!   host-derived value). A choice the guest made itself
//!   therefore survives every re-apply until the host value
//!   actually changes.
//! - Unknown/undecodable host values leave the guest value
//!   and its stamp untouched; an invalid language tag is
//!   refused, never guessed at.
//!
//! Reading Android's `LocaleList` / settings is packaging
//! (Java side) and deliberately not here: the host injects
//! [`HostLocaleSettings`], this module owns derivation and
//! the stamp rule.

/// Host settings as injected by the packaging layer.
/// `None` means "unknown / undecodable": that field is left
/// untouched on apply.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HostLocaleSettings {
    /// Ordered language tags, first choice first
    /// (Android `LocaleList` order), e.g. `["hi-IN", "en"]`.
    /// Empty means unknown.
    pub languages: Vec<String>,
    /// The host default locale tag (`Locale.getDefault()`).
    /// Recorded only so callers/tests can prove it is NOT
    /// used: derivation never reads this field.
    pub default_language: Option<String>,
    /// Host region (country) code, e.g. `"IN"`, used to
    /// complete `AppleLocale` when the first language tag
    /// carries no region of its own.
    pub region: Option<String>,
    pub hour24: Option<bool>,
    pub dark_mode: Option<bool>,
    /// Android font scale (1.0 = default).
    pub font_scale: Option<f32>,
    pub reduce_motion: Option<bool>,
    pub bold_text: Option<bool>,
}

impl HostLocaleSettings {
    /// Reduce Motion follows the animator duration scale:
    /// exactly 0 means animations are off.
    pub fn reduce_motion_from_animator_scale(scale: Option<f32>) -> Option<bool> {
        scale.filter(|s| s.is_finite()).map(|s| s == 0.0)
    }

    /// Bold Text follows the font-weight adjustment: any
    /// positive adjustment is a bold request.
    pub fn bold_text_from_font_weight_adjustment(adjustment: Option<i32>) -> Option<bool> {
        adjustment.map(|a| a > 0)
    }
}

/// The guest-visible preference values. Every field is
/// optional: `None` = never written (guest falls back to
/// its built-in default, `en_US` for locale).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuestLocalePrefs {
    /// `AppleLocale`, Apple identifier form (`hi_IN`,
    /// `zh_Hans_CN`).
    pub apple_locale: Option<String>,
    /// `AppleLanguages`, hyphenated tags in host order.
    pub apple_languages: Option<Vec<String>>,
    pub hour24: Option<bool>,
    pub dark_mode: Option<bool>,
    /// `UIContentSizeCategory` name, e.g.
    /// `UICTContentSizeCategoryL`.
    pub content_size_category: Option<String>,
    pub reduce_motion: Option<bool>,
    pub bold_text: Option<bool>,
}

/// One preference field, for apply reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleField {
    AppleLocale,
    AppleLanguages,
    Hour24,
    DarkMode,
    ContentSizeCategory,
    ReduceMotion,
    BoldText,
}

/// What one [`GuestLocaleStore::apply_host_settings`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApplyReport {
    /// Fields actually rewritten (host value changed since
    /// the stamp, or first write).
    pub written: Vec<LocaleField>,
    /// Fields whose host value was present but refused
    /// (invalid tag / unusable font scale); guest value and
    /// stamp left untouched.
    pub refused: Vec<LocaleField>,
}

/// A parsed, canonicalised language tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageTag {
    pub language: String,
    pub script: Option<String>,
    pub region: Option<String>,
    pub variants: Vec<String>,
}

impl LanguageTag {
    /// Hyphenated BCP-47-style form (`zh-Hans-CN`), the
    /// `AppleLanguages` spelling.
    pub fn hyphenated(&self) -> String {
        let mut out = self.language.clone();
        if let Some(script) = &self.script {
            out.push('-');
            out.push_str(script);
        }
        if let Some(region) = &self.region {
            out.push('-');
            out.push_str(region);
        }
        for variant in &self.variants {
            out.push('-');
            out.push_str(variant);
        }
        out
    }

    /// Underscore Apple identifier form (`zh_Hans_CN`), the
    /// `AppleLocale` / `NSLocale` spelling.
    pub fn apple_identifier(&self) -> String {
        self.hyphenated().replace('-', "_")
    }
}

/// Validate and canonicalise a language tag. Accepts `-` or
/// `_` separators. Refuses anything that is not a plausible
/// `language[-script][-region][-variant...]` tag: empty or
/// overlong subtags, digits in the language, non-ASCII,
/// single-letter language, a second script/region, or
/// extension/private-use subtags (single character). This
/// is a syntax gate, not an ISO registry lookup.
pub fn parse_language_tag(raw: &str) -> Option<LanguageTag> {
    let raw = raw.trim();
    if raw.is_empty() || !raw.is_ascii() {
        return None;
    }
    let mut parts = raw.split(['-', '_']);
    let language = parts.next()?;
    if !(2..=3).contains(&language.len()) || !language.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let mut tag = LanguageTag {
        language: language.to_ascii_lowercase(),
        script: None,
        region: None,
        variants: Vec::new(),
    };
    for part in parts {
        if part.is_empty() || part.len() > 8 || !part.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return None;
        }
        let alpha = part.bytes().all(|b| b.is_ascii_alphabetic());
        if alpha && part.len() == 4 && tag.script.is_none() && tag.region.is_none() {
            // Script: Titlecase.
            let lower = part.to_ascii_lowercase();
            let mut chars = lower.chars();
            let first = chars.next()?.to_ascii_uppercase();
            tag.script = Some(std::iter::once(first).chain(chars).collect());
        } else if ((alpha && part.len() == 2)
            || (part.len() == 3 && part.bytes().all(|b| b.is_ascii_digit())))
            && tag.region.is_none()
            && tag.variants.is_empty()
        {
            tag.region = Some(part.to_ascii_uppercase());
        } else if (5..=8).contains(&part.len())
            || (part.len() == 4 && part.as_bytes()[0].is_ascii_digit())
        {
            tag.variants.push(part.to_ascii_lowercase());
        } else {
            return None;
        }
    }
    Some(tag)
}

/// A valid region code: 2 letters or 3 digits, uppercased.
fn parse_region(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if (raw.len() == 2 && raw.bytes().all(|b| b.is_ascii_alphabetic()))
        || (raw.len() == 3 && raw.bytes().all(|b| b.is_ascii_digit()))
    {
        Some(raw.to_ascii_uppercase())
    } else {
        None
    }
}

/// Derive `AppleLocale` from the FIRST language only,
/// completing it with the host region when the tag has
/// none. `None` when there is no first language or its tag
/// is invalid (refused, not replaced by a later entry or
/// the host default). An invalid host region is ignored
/// rather than poisoning a valid language.
pub fn derive_apple_locale(settings: &HostLocaleSettings) -> Option<String> {
    let first = settings.languages.first()?;
    let mut tag = parse_language_tag(first)?;
    if tag.region.is_none() {
        if let Some(region) = settings.region.as_deref().and_then(parse_region) {
            tag.region = Some(region);
        }
    }
    Some(tag.apple_identifier())
}

/// Derive `AppleLanguages`: every entry validated,
/// canonicalised, host order kept, exact duplicates
/// dropped. `None` when the list is empty or ANY entry is
/// invalid — a partly undecodable list is left untouched
/// as a whole rather than silently reordered/truncated.
pub fn derive_apple_languages(settings: &HostLocaleSettings) -> Option<Vec<String>> {
    if settings.languages.is_empty() {
        return None;
    }
    let mut out: Vec<String> = Vec::new();
    for raw in &settings.languages {
        let tag = parse_language_tag(raw)?.hyphenated();
        if !out.contains(&tag) {
            out.push(tag);
        }
    }
    Some(out)
}

/// Content-size categories with their body-text size
/// relative to Large (17pt), smallest first.
const CONTENT_SIZE_CATEGORIES: &[(&str, f32)] = &[
    ("UICTContentSizeCategoryXS", 14.0 / 17.0),
    ("UICTContentSizeCategoryS", 15.0 / 17.0),
    ("UICTContentSizeCategoryM", 16.0 / 17.0),
    ("UICTContentSizeCategoryL", 1.0),
    ("UICTContentSizeCategoryXL", 19.0 / 17.0),
    ("UICTContentSizeCategoryXXL", 21.0 / 17.0),
    ("UICTContentSizeCategoryXXXL", 23.0 / 17.0),
    ("UICTContentSizeCategoryAccessibilityM", 28.0 / 17.0),
    ("UICTContentSizeCategoryAccessibilityL", 33.0 / 17.0),
    ("UICTContentSizeCategoryAccessibilityXL", 40.0 / 17.0),
    ("UICTContentSizeCategoryAccessibilityXXL", 47.0 / 17.0),
    ("UICTContentSizeCategoryAccessibilityXXXL", 53.0 / 17.0),
];

/// The content-size category nearest a host font scale
/// (nearest by ratio, so equal relative steps count
/// equally; ties go to the larger category). `None` for a
/// non-finite or non-positive scale.
pub fn nearest_content_size_category(font_scale: f32) -> Option<&'static str> {
    if !font_scale.is_finite() || font_scale <= 0.0 {
        return None;
    }
    let mut best: Option<(&'static str, f32)> = None;
    for (name, ratio) in CONTENT_SIZE_CATEGORIES {
        let distance = (font_scale / ratio).ln().abs();
        // `<=` so an exact tie picks the larger category.
        if best.is_none_or(|(_, d)| distance <= d) {
            best = Some((name, distance));
        }
    }
    best.map(|(name, _)| name)
}

/// Guest preference store with per-field host stamps.
///
/// `current` is what the guest sees (host writes and guest
/// overrides both land here). The stamp is the last
/// host-derived value written per field; it is what the
/// next apply compares against, so a guest override of
/// `current` never looks like a host change.
#[derive(Debug, Clone, Default)]
pub struct GuestLocaleStore {
    pub current: GuestLocalePrefs,
    stamp: GuestLocalePrefs,
}

impl GuestLocaleStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// The identifier `NSLocale` current/system should
    /// report: the stored `AppleLocale`, or the built-in
    /// `en_US` before any host write.
    pub fn current_locale_identifier(&self) -> &str {
        self.current.apple_locale.as_deref().unwrap_or("en_US")
    }

    /// `NSLocale preferredLanguages`: stored
    /// `AppleLanguages`, or `["en"]` before any host write.
    pub fn preferred_languages(&self) -> Vec<String> {
        self.current
            .apple_languages
            .clone()
            .unwrap_or_else(|| vec!["en".to_string()])
    }

    /// A guest-side choice of locale. Validated like a host
    /// tag; an invalid tag is refused (`false`) and the
    /// current value stands. Does not touch the stamp, so
    /// the choice survives re-applies until the host value
    /// changes.
    pub fn guest_override_locale(&mut self, raw: &str) -> bool {
        match parse_language_tag(raw) {
            Some(tag) => {
                self.current.apple_locale = Some(tag.apple_identifier());
                true
            }
            None => false,
        }
    }

    /// A guest-side dark-mode choice; same stamp rule as
    /// [`Self::guest_override_locale`].
    pub fn guest_override_dark_mode(&mut self, dark: bool) {
        self.current.dark_mode = Some(dark);
    }

    /// Apply host settings under the stamp rule: a field is
    /// rewritten only when its newly derived host value
    /// differs from the stamp (or was never written).
    /// Unknown fields and refused derivations leave both
    /// the guest value and the stamp untouched.
    pub fn apply_host_settings(&mut self, settings: &HostLocaleSettings) -> ApplyReport {
        let mut report = ApplyReport::default();

        // Locale fields: present-but-invalid is a refusal,
        // absent (empty list) is simply unknown.
        if !settings.languages.is_empty() {
            match derive_apple_locale(settings) {
                Some(value) => Self::write(
                    &mut self.current.apple_locale,
                    &mut self.stamp.apple_locale,
                    value,
                    LocaleField::AppleLocale,
                    &mut report,
                ),
                None => report.refused.push(LocaleField::AppleLocale),
            }
            match derive_apple_languages(settings) {
                Some(value) => Self::write(
                    &mut self.current.apple_languages,
                    &mut self.stamp.apple_languages,
                    value,
                    LocaleField::AppleLanguages,
                    &mut report,
                ),
                None => report.refused.push(LocaleField::AppleLanguages),
            }
        }
        if let Some(value) = settings.hour24 {
            Self::write(
                &mut self.current.hour24,
                &mut self.stamp.hour24,
                value,
                LocaleField::Hour24,
                &mut report,
            );
        }
        if let Some(value) = settings.dark_mode {
            Self::write(
                &mut self.current.dark_mode,
                &mut self.stamp.dark_mode,
                value,
                LocaleField::DarkMode,
                &mut report,
            );
        }
        if let Some(scale) = settings.font_scale {
            match nearest_content_size_category(scale) {
                Some(category) => Self::write(
                    &mut self.current.content_size_category,
                    &mut self.stamp.content_size_category,
                    category.to_string(),
                    LocaleField::ContentSizeCategory,
                    &mut report,
                ),
                None => report.refused.push(LocaleField::ContentSizeCategory),
            }
        }
        if let Some(value) = settings.reduce_motion {
            Self::write(
                &mut self.current.reduce_motion,
                &mut self.stamp.reduce_motion,
                value,
                LocaleField::ReduceMotion,
                &mut report,
            );
        }
        if let Some(value) = settings.bold_text {
            Self::write(
                &mut self.current.bold_text,
                &mut self.stamp.bold_text,
                value,
                LocaleField::BoldText,
                &mut report,
            );
        }
        report
    }

    fn write<T: Clone + PartialEq>(
        current: &mut Option<T>,
        stamp: &mut Option<T>,
        value: T,
        field: LocaleField,
        report: &mut ApplyReport,
    ) {
        if stamp.as_ref() == Some(&value) {
            return; // Host unchanged: guest choice survives.
        }
        *stamp = Some(value.clone());
        *current = Some(value);
        report.written.push(field);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(languages: &[&str]) -> HostLocaleSettings {
        HostLocaleSettings {
            languages: languages.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn apple_locale_comes_from_first_entry_not_default() {
        // First choice Hindi; the host default resolved to
        // English (a later entry the app has resources
        // for). AppleLocale must still be Hindi.
        let mut s = settings(&["hi-IN", "en-US"]);
        s.default_language = Some("en-US".to_string());
        assert_eq!(derive_apple_locale(&s).as_deref(), Some("hi_IN"));
        assert_eq!(
            derive_apple_languages(&s),
            Some(vec!["hi-IN".to_string(), "en-US".to_string()])
        );
    }

    #[test]
    fn apple_locale_completed_with_host_region() {
        let mut s = settings(&["hi", "en"]);
        s.region = Some("in".to_string());
        assert_eq!(derive_apple_locale(&s).as_deref(), Some("hi_IN"));
        // A region already in the tag wins over the host's.
        let mut s = settings(&["en-GB"]);
        s.region = Some("US".to_string());
        assert_eq!(derive_apple_locale(&s).as_deref(), Some("en_GB"));
        // Script is kept, canonicalised.
        assert_eq!(
            derive_apple_locale(&settings(&["zh-hans-cn"])).as_deref(),
            Some("zh_Hans_CN")
        );
        // Invalid host region does not poison the language.
        let mut s = settings(&["hi"]);
        s.region = Some("INDIA!".to_string());
        assert_eq!(derive_apple_locale(&s).as_deref(), Some("hi"));
    }

    #[test]
    fn invalid_tags_are_refused() {
        for bad in [
            "",
            "e",
            "en-",
            "-en",
            "en--US",
            "e1-US",
            "english-US",
            "en_US_POSIX_EXTRA_LONG",
            "en-x-private",
            "hi-हिन्दी",
            "en-12",
            "zh-Hans-Hant",
            "en-US-GB",
        ] {
            assert_eq!(parse_language_tag(bad), None, "{bad:?} must be refused");
        }
        // First entry invalid: refused outright, the valid
        // second entry is NOT promoted.
        let s = settings(&["!!", "en-US"]);
        assert_eq!(derive_apple_locale(&s), None);
        assert_eq!(derive_apple_languages(&s), None);
        // Underscore input and case are canonicalised.
        assert_eq!(
            parse_language_tag("EN_us").map(|t| t.hyphenated()),
            Some("en-US".to_string())
        );
    }

    #[test]
    fn stamp_no_rewrite_and_guest_override_survives() {
        let mut store = GuestLocaleStore::new();
        let mut s = settings(&["hi-IN", "en"]);
        s.dark_mode = Some(true);
        let first = store.apply_host_settings(&s);
        assert_eq!(
            first.written,
            vec![
                LocaleField::AppleLocale,
                LocaleField::AppleLanguages,
                LocaleField::DarkMode
            ]
        );
        assert_eq!(store.current_locale_identifier(), "hi_IN");

        // Guest chooses otherwise; host re-applies unchanged.
        assert!(store.guest_override_locale("fr-FR"));
        store.guest_override_dark_mode(false);
        let again = store.apply_host_settings(&s);
        assert!(
            again.written.is_empty(),
            "unchanged host must not rewrite: {again:?}"
        );
        assert_eq!(store.current_locale_identifier(), "fr_FR");
        assert_eq!(store.current.dark_mode, Some(false));

        // Host actually changes: that field is rewritten,
        // the still-unchanged one keeps the guest choice.
        s.languages = vec!["ta-IN".to_string(), "en".to_string()];
        let changed = store.apply_host_settings(&s);
        assert_eq!(
            changed.written,
            vec![LocaleField::AppleLocale, LocaleField::AppleLanguages]
        );
        assert_eq!(store.current_locale_identifier(), "ta_IN");
        assert_eq!(store.current.dark_mode, Some(false));
    }

    #[test]
    fn unknown_and_refused_fields_leave_guest_untouched() {
        let mut store = GuestLocaleStore::new();
        let mut s = settings(&["hi-IN"]);
        s.hour24 = Some(true);
        store.apply_host_settings(&s);

        // Everything unknown: nothing moves.
        let report = store.apply_host_settings(&HostLocaleSettings::default());
        assert!(report.written.is_empty() && report.refused.is_empty());
        assert_eq!(store.current_locale_identifier(), "hi_IN");
        assert_eq!(store.current.hour24, Some(true));

        // Undecodable language list + bad font scale:
        // refused, prior values stand, and the stamp is not
        // poisoned (re-applying the good settings is still
        // a no-op rather than a rewrite).
        let mut bad = settings(&["not a tag"]);
        bad.font_scale = Some(f32::NAN);
        let report = store.apply_host_settings(&bad);
        assert_eq!(
            report.refused,
            vec![
                LocaleField::AppleLocale,
                LocaleField::AppleLanguages,
                LocaleField::ContentSizeCategory
            ]
        );
        assert_eq!(store.current_locale_identifier(), "hi_IN");
        assert!(store.apply_host_settings(&s).written.is_empty());
    }

    #[test]
    fn content_size_category_nearest_font_scale() {
        assert_eq!(
            nearest_content_size_category(1.0),
            Some("UICTContentSizeCategoryL")
        );
        assert_eq!(
            nearest_content_size_category(0.87),
            Some("UICTContentSizeCategoryS")
        );
        assert_eq!(
            nearest_content_size_category(1.15),
            Some("UICTContentSizeCategoryXL")
        );
        assert_eq!(
            nearest_content_size_category(1.3),
            Some("UICTContentSizeCategoryXXXL")
        );
        assert_eq!(
            nearest_content_size_category(2.0),
            Some("UICTContentSizeCategoryAccessibilityL")
        );
        assert_eq!(
            nearest_content_size_category(9.0),
            Some("UICTContentSizeCategoryAccessibilityXXXL")
        );
        assert_eq!(nearest_content_size_category(0.0), None);
        assert_eq!(nearest_content_size_category(-1.0), None);
        assert_eq!(nearest_content_size_category(f32::INFINITY), None);

        // A scale change inside one category does not
        // rewrite (stamp is the category, not the scale).
        let mut store = GuestLocaleStore::new();
        let mut s = HostLocaleSettings::default();
        s.font_scale = Some(1.0);
        assert_eq!(store.apply_host_settings(&s).written.len(), 1);
        s.font_scale = Some(1.02);
        assert!(store.apply_host_settings(&s).written.is_empty());
        s.font_scale = Some(1.3);
        assert_eq!(store.apply_host_settings(&s).written.len(), 1);
    }

    #[test]
    fn appearance_derivations() {
        assert_eq!(
            HostLocaleSettings::reduce_motion_from_animator_scale(Some(0.0)),
            Some(true)
        );
        assert_eq!(
            HostLocaleSettings::reduce_motion_from_animator_scale(Some(1.0)),
            Some(false)
        );
        assert_eq!(
            HostLocaleSettings::reduce_motion_from_animator_scale(None),
            None
        );
        assert_eq!(
            HostLocaleSettings::bold_text_from_font_weight_adjustment(Some(300)),
            Some(true)
        );
        assert_eq!(
            HostLocaleSettings::bold_text_from_font_weight_adjustment(Some(0)),
            Some(false)
        );
        assert_eq!(
            HostLocaleSettings::bold_text_from_font_weight_adjustment(None),
            None
        );
    }

    #[test]
    fn defaults_before_any_host_write() {
        let store = GuestLocaleStore::new();
        assert_eq!(store.current_locale_identifier(), "en_US");
        assert_eq!(store.preferred_languages(), vec!["en".to_string()]);
        // Duplicate languages collapse, order kept.
        let s = settings(&["hi-IN", "en", "hi-IN"]);
        assert_eq!(
            derive_apple_languages(&s),
            Some(vec!["hi-IN".to_string(), "en".to_string()])
        );
    }
}
