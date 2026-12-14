//! Coverage classification and hit census for the audit loop.
//!
//! Extraction (what an IPA references) lives in
//! `ipa_loader::audit`. This module answers the other half:
//! which of those references the runtime implements for real,
//! which fall back to bulk stubs, and — after a run — which
//! missing pieces the app actually used, counted. The census
//! is the worklist: real implementations get built in hit
//! order instead of by guessing.

use std::collections::HashMap;

use ipa_loader::audit::{ImageAudit, IpaAudit};
use objc_runtime::direct::BridgeCore;

use crate::hle_dispatch::CoverageProbe;

/// Whether a class has dispatch routing or is a placeholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassCoverage {
    /// Registry or hand-written routing implements its methods.
    Routed,
    /// Registered with no routing: NSObject basics work,
    /// `alloc` returns a generic object, other selectors
    /// return zero and are counted in the census.
    Placeholder,
    /// Defined by the app itself; runs as guest code.
    GuestDefined,
}

/// Whether an imported symbol resolves to a real
/// implementation or to a bulk trap stub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolCoverage {
    Real,
    BulkTrap,
}

/// One class in a coverage report.
#[derive(Debug, Clone)]
pub struct ClassReport {
    pub name: String,
    pub framework: String,
    pub coverage: ClassCoverage,
}

/// One selector in a coverage report.
#[derive(Debug, Clone)]
pub struct SelectorReport {
    pub selector: String,
    /// True when at least one class in the image that could
    /// receive it implements it. Selectors are not tied to a
    /// receiver statically, so this is "covered somewhere the
    /// image can reach": any imported or defined class (or its
    /// superclass chain) implements it.
    pub covered: bool,
}

/// One imported symbol in a coverage report.
#[derive(Debug, Clone)]
pub struct SymbolReport {
    pub name: String,
    pub library: String,
    pub weak: bool,
    pub coverage: SymbolCoverage,
}

/// Coverage for one image.
#[derive(Debug, Clone)]
pub struct ImageCoverage {
    pub image_name: String,
    pub classes: Vec<ClassReport>,
    pub selectors: Vec<SelectorReport>,
    pub symbols: Vec<SymbolReport>,
}

impl ImageCoverage {
    pub fn classes_routed(&self) -> usize {
        self.classes
            .iter()
            .filter(|c| c.coverage != ClassCoverage::Placeholder)
            .count()
    }

    pub fn selectors_covered(&self) -> usize {
        self.selectors.iter().filter(|s| s.covered).count()
    }

    pub fn symbols_real(&self) -> usize {
        self.symbols
            .iter()
            .filter(|s| s.coverage == SymbolCoverage::Real)
            .count()
    }
}

/// Coverage for a whole IPA.
#[derive(Debug, Clone)]
pub struct CoverageReport {
    pub bundle_id: String,
    pub bundle_name: String,
    pub version: String,
    pub images: Vec<ImageCoverage>,
}

/// Per-framework class coverage: (framework, routed, total).
pub fn framework_coverage(report: &CoverageReport) -> Vec<(String, usize, usize)> {
    let mut totals: HashMap<String, (usize, usize)> = HashMap::new();
    for image in &report.images {
        for class in &image.classes {
            let entry = totals.entry(class.framework.clone()).or_insert((0, 0));
            entry.1 += 1;
            if class.coverage != ClassCoverage::Placeholder {
                entry.0 += 1;
            }
        }
    }
    let mut out: Vec<(String, usize, usize)> = totals
        .into_iter()
        .map(|(framework, (routed, total))| (framework, routed, total))
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Framework a class belongs to, by registry membership first,
/// then by the conventional class-name prefix.
pub fn class_framework(probe: &CoverageProbe, name: &str) -> &'static str {
    if probe.is_uikit_class(name) {
        return "UIKit";
    }
    if probe.is_foundation_class(name) {
        return "Foundation";
    }
    framework_for_prefix(name)
}

fn framework_for_prefix(name: &str) -> &'static str {
    // Longest-prefix table; checked in order.
    const TABLE: &[(&str, &str)] = &[
        ("AVAudio", "AVFoundation"),
        ("AVPlayer", "AVFoundation"),
        ("AVAsset", "AVFoundation"),
        ("AVCapture", "AVFoundation"),
        ("AV", "AVFoundation"),
        ("WK", "WebKit"),
        ("JS", "JavaScriptCore"),
        ("CA", "QuartzCore"),
        ("CG", "CoreGraphics"),
        ("CI", "CoreImage"),
        ("MTL", "Metal"),
        ("UI", "UIKit"),
        ("NS", "Foundation"),
        ("CF", "CoreFoundation"),
        ("MK", "MapKit"),
        ("CL", "CoreLocation"),
        ("EK", "EventKit"),
        ("CN", "Contacts"),
        ("PH", "Photos"),
        ("HK", "HealthKit"),
        ("CM", "CoreMotion"),
        ("CB", "CoreBluetooth"),
        ("NFC", "CoreNFC"),
        ("MP", "MediaPlayer"),
        ("ML", "CoreML"),
        ("SKPayment", "StoreKit"),
        ("SKProduct", "StoreKit"),
        ("SKStore", "StoreKit"),
        ("SKOverlay", "StoreKit"),
        ("SK", "SpriteKit"),
        ("SCN", "SceneKit"),
        ("GK", "GameCenter"),
        ("CK", "CloudKit"),
        ("IN", "Intents"),
        ("PK", "PassKit"),
        ("HM", "HomeKit"),
        ("CX", "CallKit"),
        ("CP", "CarPlay"),
        ("SF", "SafariServices"),
        ("MF", "MessageUI"),
        ("AS", "AdSupport"),
        ("LA", "LocalAuthentication"),
        ("CS", "CoreSpotlight"),
        ("NE", "NetworkExtension"),
        ("NW", "Network"),
        ("MC", "MultipeerConnectivity"),
        ("WCSession", "WatchConnectivity"),
        ("AR", "ARKit"),
        ("SC", "SceneKit"),
    ];
    for (prefix, framework) in TABLE {
        if name.starts_with(prefix) {
            return framework;
        }
    }
    "Other"
}

/// Classify every reference in an IPA audit.
pub fn coverage_report(audit: &IpaAudit) -> CoverageReport {
    let mut probe = CoverageProbe::new().expect("coverage probe bridge");
    let images = audit
        .images
        .iter()
        .map(|image| image_coverage(&mut probe, image))
        .collect();
    CoverageReport {
        bundle_id: audit.bundle_id.clone(),
        bundle_name: audit.bundle_name.clone(),
        version: audit.version.clone(),
        images,
    }
}

fn image_coverage(probe: &mut CoverageProbe, image: &ImageAudit) -> ImageCoverage {
    let defined: Vec<&str> = image
        .defined_classes
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    let mut classes: Vec<ClassReport> = Vec::new();
    for name in &image.imported_classes {
        classes.push(ClassReport {
            framework: class_framework(probe, name).to_string(),
            coverage: if probe.class_routed(name) {
                ClassCoverage::Routed
            } else {
                ClassCoverage::Placeholder
            },
            name: name.clone(),
        });
    }
    for class in &image.defined_classes {
        classes.push(ClassReport {
            framework: "App".to_string(),
            coverage: ClassCoverage::GuestDefined,
            name: class.name.clone(),
        });
    }
    classes.sort_by(|a, b| a.name.cmp(&b.name));

    // Selector coverage: covered when any class the image can
    // reach implements it. Guest-defined classes implement
    // their own method lists.
    let guest_methods: Vec<&str> = image
        .defined_classes
        .iter()
        .flat_map(|c| {
            c.instance_methods
                .iter()
                .chain(c.class_methods.iter())
                .map(|m| m.as_str())
        })
        .collect();
    let reachable: Vec<&str> = image
        .imported_classes
        .iter()
        .map(|c| c.as_str())
        .chain(defined.iter().copied())
        .collect();
    let selectors = image
        .selectors
        .iter()
        .map(|selector| {
            let covered = guest_methods.contains(&selector.as_str())
                || reachable
                    .iter()
                    .any(|class| probe.selector_covered(class, selector));
            SelectorReport {
                selector: selector.clone(),
                covered,
            }
        })
        .collect();

    let symbols = image
        .undefined
        .iter()
        .map(|symbol| SymbolReport {
            coverage: if probe.symbol_real(&symbol.name) {
                SymbolCoverage::Real
            } else {
                SymbolCoverage::BulkTrap
            },
            name: symbol.name.clone(),
            library: symbol.library.clone(),
            weak: symbol.weak,
        })
        .collect();

    ImageCoverage {
        image_name: image.image_name.clone(),
        classes,
        selectors,
        symbols,
    }
}

/// Which provider route an undefined import takes across the
/// whole guest closure. `coverage_report` collapses these to
/// Real/BulkTrap per image; the closure report separates the
/// cases that are not runtime work (guest-provided, weak-zero)
/// from the real hole (strong, unprovided).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProviderRoute {
    /// Another image in the closure defines the symbol (or
    /// re-exports it from a guest image that does). Guest
    /// code satisfies the bind; no runtime work.
    GuestProvided,
    /// Weak import with no provider anywhere: dyld binds 0.
    /// Legal, not a coverage hole.
    WeakZero,
    /// The runtime dispatch provides it (`CoverageProbe`).
    Real,
    /// Strong import, no provider: the real hole. Binds to a
    /// bulk trap stub today.
    BulkTrap,
}

/// One undefined import classified by provider route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureSymbol {
    pub name: String,
    /// Library named by the import's two-level ordinal.
    pub library: String,
    /// Weak only when every importer imports it weakly; one
    /// strong importer makes the closure entry strong.
    pub weak: bool,
    pub route: ProviderRoute,
    /// Guest image that defines it, for `GuestProvided`.
    pub provider: Option<String>,
    /// Images importing it (deduplicated, audit order).
    pub importers: Vec<String>,
}

/// Per-image detail: every undefined import of one image with
/// its route, before closure deduplication.
#[derive(Debug, Clone)]
pub struct ImageClosure {
    pub image_name: String,
    pub symbols: Vec<ClosureSymbol>,
}

impl ImageClosure {
    pub fn count(&self, route: ProviderRoute) -> usize {
        self.symbols.iter().filter(|s| s.route == route).count()
    }
}

/// Route totals for one named library, over deduplicated
/// closure symbols.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryRouteTotals {
    pub library: String,
    pub guest_provided: usize,
    pub weak_zero: usize,
    pub real: usize,
    pub bulk_trap: usize,
}

impl LibraryRouteTotals {
    pub fn total(&self) -> usize {
        self.guest_provided + self.weak_zero + self.real + self.bulk_trap
    }

    fn add(&mut self, route: ProviderRoute) {
        match route {
            ProviderRoute::GuestProvided => self.guest_provided += 1,
            ProviderRoute::WeakZero => self.weak_zero += 1,
            ProviderRoute::Real => self.real += 1,
            ProviderRoute::BulkTrap => self.bulk_trap += 1,
        }
    }
}

/// Closure-wide route counts over deduplicated symbols.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClosureSummary {
    pub guest_provided: usize,
    pub weak_zero: usize,
    pub real: usize,
    pub bulk_trap: usize,
}

impl ClosureSummary {
    pub fn total(&self) -> usize {
        self.guest_provided + self.weak_zero + self.real + self.bulk_trap
    }

    pub fn count(&self, route: ProviderRoute) -> usize {
        match route {
            ProviderRoute::GuestProvided => self.guest_provided,
            ProviderRoute::WeakZero => self.weak_zero,
            ProviderRoute::Real => self.real,
            ProviderRoute::BulkTrap => self.bulk_trap,
        }
    }

    /// Share of deduplicated closure imports on this route.
    pub fn percent(&self, route: ProviderRoute) -> f64 {
        if self.total() == 0 {
            0.0
        } else {
            100.0 * self.count(route) as f64 / self.total() as f64
        }
    }

    /// Imports that bind to something real (guest or runtime)
    /// or legally to zero: everything except the hole.
    pub fn satisfied_percent(&self) -> f64 {
        100.0 - self.percent(ProviderRoute::BulkTrap)
    }
}

/// Provider-route classification for a whole IPA closure.
#[derive(Debug, Clone)]
pub struct ClosureReport {
    pub bundle_id: String,
    pub bundle_name: String,
    pub version: String,
    /// Per-image detail, imports not deduplicated.
    pub images: Vec<ImageClosure>,
    /// Deduplicated by (name, library): the same symbol
    /// imported by several images counts once here. The same
    /// name bound from two libraries is two entries — they
    /// are different two-level binds.
    pub symbols: Vec<ClosureSymbol>,
    /// Per-library totals over `symbols`, sorted by library.
    pub libraries: Vec<LibraryRouteTotals>,
    pub summary: ClosureSummary,
}

/// Basename of a library path (`@rpath/Foo.framework/Foo`
/// and `/System/.../UIKit` both reduce to the last segment).
fn library_basename(library: &str) -> &str {
    library.rsplit('/').next().unwrap_or(library)
}

/// The guest image an import's library names, if any. A
/// library matches a guest image when its basename equals the
/// image's install-name basename, its bundle name without
/// `.framework`, or it contains `/{image_name}/` (embedded
/// framework paths). System paths match nothing in the
/// closure, which is what makes them runtime territory.
fn guest_image_for_library<'a>(audit: &'a IpaAudit, library: &str) -> Option<&'a ImageAudit> {
    let base = library_basename(library);
    audit.images.iter().find(|image| {
        image
            .install_name
            .as_deref()
            .is_some_and(|install| library_basename(install) == base)
            || image.image_name == base
            || image.image_name.strip_suffix(".framework") == Some(base)
            || library.contains(&format!("/{}/", image.image_name))
    })
}

/// Outcome of resolving a symbol inside one guest image,
/// following re-export chains.
enum GuestResolution {
    /// Defined by this guest image (name of the definer).
    Defined(String),
    /// Re-exported onward to a non-guest library: the bind
    /// leaves the closure, so runtime/weak rules apply to
    /// `imported_name` in that library.
    LeavesClosure {
        library: String,
        imported_name: String,
    },
    /// The named guest image neither defines nor re-exports
    /// it: under two-level namespace nothing else can satisfy
    /// the bind.
    Missing,
}

fn resolve_in_guest(
    audit: &IpaAudit,
    image: &ImageAudit,
    name: &str,
    depth: usize,
) -> GuestResolution {
    if image.defined_symbols.iter().any(|s| s == name) {
        return GuestResolution::Defined(image.image_name.clone());
    }
    if depth >= 16 {
        return GuestResolution::Missing;
    }
    let Some(reexport) = image.reexports.iter().find(|r| r.name == name) else {
        return GuestResolution::Missing;
    };
    // Ordinal 0 in the trie is the image itself.
    if reexport.library == "ordinal 0" {
        return resolve_in_guest(audit, image, &reexport.imported_name, depth + 1);
    }
    match guest_image_for_library(audit, &reexport.library) {
        Some(next) => resolve_in_guest(audit, next, &reexport.imported_name, depth + 1),
        None => GuestResolution::LeavesClosure {
            library: reexport.library.clone(),
            imported_name: reexport.imported_name.clone(),
        },
    }
}

/// Classify one import. Precedence is dyld's two-level
/// namespace: the library named by the import's ordinal
/// decides, and only that library's provider counts.
///
/// - Named library is a guest image defining the symbol (or
///   re-exporting it from a guest definer): `GuestProvided`,
///   even when the runtime also provides the name — the
///   ordinal wins over the runtime.
/// - Named guest image re-exports it to a system library:
///   the bind leaves the closure; runtime/weak rules apply
///   to the re-exported name.
/// - Named guest image lacks it: `WeakZero` if weak, else
///   `BulkTrap`. A runtime implementation under the same
///   name does not rescue a two-level bind to a guest
///   library, and neither does a definition in some other
///   guest image.
/// - Named library is not in the closure (system library):
///   `Real` when the runtime provides it, else `WeakZero`
///   if weak, else `BulkTrap`. A same-named guest definition
///   does not satisfy a system-library bind.
/// - Special ordinals (`ordinal 253/254/255`, main-executable
///   / flat / self binds): searched across the closure (or
///   the importing image for self) before runtime rules,
///   matching dyld's flat lookup.
fn classify_import(
    audit: &IpaAudit,
    importer: &ImageAudit,
    name: &str,
    library: &str,
    weak: bool,
    is_real: &mut dyn FnMut(&str) -> bool,
) -> (ProviderRoute, Option<String>) {
    let unprovided = if weak {
        ProviderRoute::WeakZero
    } else {
        ProviderRoute::BulkTrap
    };
    let runtime_or_unprovided = |symbol: &str, is_real: &mut dyn FnMut(&str) -> bool| {
        if is_real(symbol) {
            (ProviderRoute::Real, None)
        } else {
            (unprovided, None)
        }
    };

    match library {
        // Flat lookup and main-executable binds search the
        // closure; self binds search the importing image.
        "ordinal 254" | "ordinal 253" => {
            for image in &audit.images {
                if let GuestResolution::Defined(provider) = resolve_in_guest(audit, image, name, 0)
                {
                    return (ProviderRoute::GuestProvided, Some(provider));
                }
            }
            return runtime_or_unprovided(name, is_real);
        }
        "ordinal 255" => {
            if let GuestResolution::Defined(provider) = resolve_in_guest(audit, importer, name, 0) {
                return (ProviderRoute::GuestProvided, Some(provider));
            }
            return (unprovided, None);
        }
        _ => {}
    }

    match guest_image_for_library(audit, library) {
        Some(image) => match resolve_in_guest(audit, image, name, 0) {
            GuestResolution::Defined(provider) => (ProviderRoute::GuestProvided, Some(provider)),
            GuestResolution::LeavesClosure { imported_name, .. } => {
                runtime_or_unprovided(&imported_name, is_real)
            }
            GuestResolution::Missing => (unprovided, None),
        },
        None => runtime_or_unprovided(name, is_real),
    }
}

/// Closure-wide provider-route report, probing the runtime
/// with `CoverageProbe` for the `Real` route.
pub fn closure_report(audit: &IpaAudit) -> ClosureReport {
    let mut probe = CoverageProbe::new().expect("coverage probe bridge");
    closure_report_with(audit, &mut |name| probe.symbol_real(name))
}

/// `closure_report` with the runtime-`Real` test supplied by
/// the caller (tests pin the real set; the probe-backed
/// entry point above is the production path).
pub fn closure_report_with(
    audit: &IpaAudit,
    is_real: &mut dyn FnMut(&str) -> bool,
) -> ClosureReport {
    let mut images: Vec<ImageClosure> = Vec::new();
    // Dedupe by (name, library), preserving first-seen order.
    let mut symbols: Vec<ClosureSymbol> = Vec::new();
    let mut index: HashMap<(String, String), usize> = HashMap::new();

    for image in &audit.images {
        let mut detail: Vec<ClosureSymbol> = Vec::new();
        for import in &image.undefined {
            let (route, provider) = classify_import(
                audit,
                image,
                &import.name,
                &import.library,
                import.weak,
                is_real,
            );
            detail.push(ClosureSymbol {
                name: import.name.clone(),
                library: import.library.clone(),
                weak: import.weak,
                route,
                provider: provider.clone(),
                importers: vec![image.image_name.clone()],
            });

            let key = (import.name.clone(), import.library.clone());
            match index.get(&key) {
                Some(&i) => {
                    let entry = &mut symbols[i];
                    if !entry.importers.contains(&image.image_name) {
                        entry.importers.push(image.image_name.clone());
                    }
                    // One strong importer makes the closure
                    // entry strong: a weak-zero verdict must
                    // not hide a strong importer's hole. The
                    // route follows the merged weakness.
                    if entry.weak && !import.weak {
                        entry.weak = false;
                        if entry.route == ProviderRoute::WeakZero {
                            entry.route = ProviderRoute::BulkTrap;
                        }
                    }
                }
                None => {
                    index.insert(key, symbols.len());
                    symbols.push(ClosureSymbol {
                        name: import.name.clone(),
                        library: import.library.clone(),
                        weak: import.weak,
                        route,
                        provider,
                        importers: vec![image.image_name.clone()],
                    });
                }
            }
        }
        images.push(ImageClosure {
            image_name: image.image_name.clone(),
            symbols: detail,
        });
    }

    let mut summary = ClosureSummary::default();
    let mut by_library: HashMap<String, LibraryRouteTotals> = HashMap::new();
    for symbol in &symbols {
        match symbol.route {
            ProviderRoute::GuestProvided => summary.guest_provided += 1,
            ProviderRoute::WeakZero => summary.weak_zero += 1,
            ProviderRoute::Real => summary.real += 1,
            ProviderRoute::BulkTrap => summary.bulk_trap += 1,
        }
        by_library
            .entry(symbol.library.clone())
            .or_insert_with(|| LibraryRouteTotals {
                library: symbol.library.clone(),
                ..Default::default()
            })
            .add(symbol.route);
    }
    let mut libraries: Vec<LibraryRouteTotals> = by_library.into_values().collect();
    libraries.sort_by(|a, b| a.library.cmp(&b.library));

    ClosureReport {
        bundle_id: audit.bundle_id.clone(),
        bundle_name: audit.bundle_name.clone(),
        version: audit.version.clone(),
        images,
        symbols,
        libraries,
        summary,
    }
}

/// One (class, selector) dispatch count from a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CensusEntry {
    pub class: String,
    pub selector: String,
    pub count: u64,
    pub implemented: bool,
}

/// Coverage of one framework's registry surface.
#[derive(Debug, Clone, Default)]
pub struct FrameworkCoverage {
    pub framework: String,
    pub classes_real: usize,
    pub classes_stub: usize,
    pub selectors_real: usize,
    pub selectors_stub: usize,
    pub functions_real: usize,
    pub functions_stub: usize,
    pub constants_real: usize,
    pub constants_stub: usize,
    pub swift_types: usize,
    pub swift_functions: usize,
}

impl FrameworkCoverage {
    pub fn real(&self) -> usize {
        self.classes_real + self.selectors_real + self.functions_real + self.constants_real
    }

    pub fn stub(&self) -> usize {
        // Swift surface counts as stub: no per-symbol real
        // detection for Swift yet, so it belongs in the
        // denominator (System is Swift-only and would
        // otherwise read 0/0).
        self.classes_stub
            + self.selectors_stub
            + self.functions_stub
            + self.constants_stub
            + self.swift_types
            + self.swift_functions
    }

    pub fn total(&self) -> usize {
        self.real() + self.stub()
    }

    /// Percentage of the framework surface with a real
    /// implementation. The rest exists as bulk stubs.
    pub fn real_percent(&self) -> f64 {
        if self.total() == 0 {
            0.0
        } else {
            100.0 * self.real() as f64 / self.total() as f64
        }
    }
}

/// Coverage of the whole API registry: per framework and
/// overall. The registry is the SDK surface unioned with
/// classes/selectors the runtime registries know beyond the
/// SDK snapshot (newer-OS APIs implemented in milestone
/// rounds). "Stub" means the entry exists through the bulk
/// mechanism: placeholder class, zero-return selector, trap
/// function, or zeroed data slot. Nothing in the registry is
/// missing: every entry binds.
#[derive(Debug, Clone, Default)]
pub struct RegistryCoverage {
    pub frameworks: Vec<FrameworkCoverage>,
    pub overall_real_percent: f64,
    pub runtime_only_classes: usize,
    pub runtime_only_selectors: usize,
    /// Implementation wave order: (framework, third-party
    /// demand, score). Score is demand weighted by the
    /// stub share, so high-demand low-coverage frameworks
    /// come first.
    pub wave_order: Vec<(String, usize, f64)>,
    /// Darling Pocket cross-check: (framework, our real %,
    /// lacking entirely). Lacking means absent from the
    /// registry or with no real entries at all.
    pub darling_crosscheck: Vec<(String, f64, bool)>,
}

/// Frameworks Darling Pocket covers (PR #1468), cross-checked
/// against our registry.
pub const DARLING_FRAMEWORKS: &[&str] = &[
    "UserNotifications",
    "StoreKit",
    "AuthenticationServices",
    "SpriteKit",
    "BackgroundTasks",
    "OpenGLES",
    "AudioToolbox",
    "CoreImage",
    "AVKit",
];

pub fn registry_coverage(probe: &mut CoverageProbe) -> RegistryCoverage {
    use std::collections::{HashMap, HashSet};
    let covered = probe.covered_selector_set();
    let mut by_framework: HashMap<String, FrameworkCoverage> = HashMap::new();
    fn entry<'a>(
        map: &'a mut HashMap<String, FrameworkCoverage>,
        framework: &str,
    ) -> &'a mut FrameworkCoverage {
        map.entry(framework.to_string())
            .or_insert_with(|| FrameworkCoverage {
                framework: framework.to_string(),
                ..Default::default()
            })
    }

    let mut registry_classes: HashSet<&str> = HashSet::new();
    for (framework, name, _) in api_registry::CLASSES {
        registry_classes.insert(name);
        let fw = entry(&mut by_framework, framework);
        if probe.class_routed(name) {
            fw.classes_real += 1;
        } else {
            fw.classes_stub += 1;
        }
    }
    let mut registry_selectors: HashSet<(&str, &str)> = HashSet::new();
    for (framework, owner, selector, _) in api_registry::SELECTORS {
        registry_selectors.insert((owner, selector));
        let fw = entry(&mut by_framework, framework);
        if covered.contains(&(owner.to_string(), selector.to_string())) {
            fw.selectors_real += 1;
        } else {
            fw.selectors_stub += 1;
        }
    }
    for (library, symbol) in api_registry::FUNCTIONS {
        let fw = entry(&mut by_framework, library);
        if probe.symbol_real(symbol) {
            fw.functions_real += 1;
        } else {
            fw.functions_stub += 1;
        }
    }
    for (framework, symbol) in api_registry::CONSTANTS {
        let fw = entry(&mut by_framework, framework);
        if probe.symbol_real(symbol) {
            fw.constants_real += 1;
        } else {
            fw.constants_stub += 1;
        }
    }
    for (framework, _, _) in api_registry::SWIFT_TYPES {
        entry(&mut by_framework, framework).swift_types += 1;
    }
    for (framework, _) in api_registry::SWIFT_FUNCTIONS {
        entry(&mut by_framework, framework).swift_functions += 1;
    }

    // Runtime union: classes/selectors the runtime knows
    // beyond the SDK snapshot count as real registry entries.
    let mut runtime_only_classes = 0usize;
    for name in probe.runtime_classes() {
        if !registry_classes.contains(name.as_str()) {
            runtime_only_classes += 1;
            let framework = class_framework(probe, &name);
            let fw = entry(&mut by_framework, framework);
            if probe.class_routed(&name) {
                fw.classes_real += 1;
            } else {
                fw.classes_stub += 1;
            }
        }
    }
    let mut runtime_only_selectors = 0usize;
    for (class, selector) in &covered {
        if registry_selectors.contains(&(class.as_str(), selector.as_str())) {
            continue;
        }
        // Inherited implementations are not union additions:
        // if a registry ancestor already lists this selector,
        // that entry carries the count. Without this, the
        // NSObject basics would count once per subclass.
        let mut ancestor = probe.superclass_of(class);
        let mut inherited = false;
        for _ in 0..32 {
            let Some(name) = ancestor else { break };
            if registry_selectors.contains(&(name.as_str(), selector.as_str())) {
                inherited = true;
                break;
            }
            ancestor = probe.superclass_of(&name);
        }
        if inherited {
            continue;
        }
        runtime_only_selectors += 1;
        let framework = class_framework(probe, class);
        entry(&mut by_framework, framework).selectors_real += 1;
    }

    let mut frameworks: Vec<FrameworkCoverage> = by_framework.into_values().collect();
    frameworks.sort_by(|a, b| a.framework.cmp(&b.framework));
    let real: usize = frameworks.iter().map(|f| f.real()).sum();
    let total: usize = frameworks.iter().map(|f| f.total()).sum();

    // Wave order from third-party demand weighted by stub
    // share: the frameworks real libraries need most, where
    // we are weakest, come first.
    let mut wave_order: Vec<(String, usize, f64)> = api_registry::framework_demand()
        .into_iter()
        .map(|(framework, demand)| {
            let stub_share = frameworks
                .iter()
                .find(|f| f.framework == framework)
                .map(|f| {
                    if f.total() == 0 {
                        1.0
                    } else {
                        f.stub() as f64 / f.total() as f64
                    }
                })
                .unwrap_or(1.0);
            (framework.to_string(), demand, demand as f64 * stub_share)
        })
        .collect();
    wave_order.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

    let darling_crosscheck: Vec<(String, f64, bool)> = DARLING_FRAMEWORKS
        .iter()
        .map(|framework| {
            let found = frameworks.iter().find(|f| f.framework == *framework);
            match found {
                Some(fw) => (framework.to_string(), fw.real_percent(), fw.real() == 0),
                None => (framework.to_string(), 0.0, true),
            }
        })
        .collect();

    RegistryCoverage {
        frameworks,
        overall_real_percent: if total == 0 {
            0.0
        } else {
            100.0 * real as f64 / total as f64
        },
        runtime_only_classes,
        runtime_only_selectors,
        wave_order,
        darling_crosscheck,
    }
}

/// How an IPA's references sit against the registry: every
/// referenced class/selector/symbol that the registry knows
/// binds (real or stub); references outside the registry are
/// private or newer-OS APIs, still bulk-bound by name.
#[derive(Debug, Clone, Default)]
pub struct RegistryMembership {
    pub classes_in: usize,
    pub classes_outside: Vec<String>,
    pub selectors_in: usize,
    pub selectors_outside: Vec<String>,
    pub symbols_in: usize,
    pub symbols_outside: Vec<String>,
}

pub fn registry_membership(audit: &IpaAudit) -> RegistryMembership {
    use std::collections::HashSet;
    let known_selectors: HashSet<&str> = api_registry::SELECTORS
        .iter()
        .map(|(_, _, selector, _)| *selector)
        .collect();
    let mut membership = RegistryMembership::default();
    for image in &audit.images {
        for class in &image.imported_classes {
            if api_registry::is_registered_class(class) {
                membership.classes_in += 1;
            } else {
                membership.classes_outside.push(class.clone());
            }
        }
        for selector in &image.selectors {
            if known_selectors.contains(selector.as_str()) {
                membership.selectors_in += 1;
            } else {
                membership.selectors_outside.push(selector.clone());
            }
        }
        for symbol in &image.undefined {
            let class_symbol = symbol
                .name
                .strip_prefix("_OBJC_CLASS_$_")
                .or_else(|| symbol.name.strip_prefix("_OBJC_METACLASS_$_"));
            let known = match class_symbol {
                Some(class) => api_registry::is_registered_class(class),
                None => api_registry::symbol_kind(&symbol.name).is_some(),
            };
            if known {
                membership.symbols_in += 1;
            } else {
                membership.symbols_outside.push(symbol.name.clone());
            }
        }
    }
    membership.classes_outside.sort();
    membership.classes_outside.dedup();
    membership.selectors_outside.sort();
    membership.selectors_outside.dedup();
    membership.symbols_outside.sort();
    membership.symbols_outside.dedup();
    membership
}

/// Aggregate a run's dispatch log and bulk-trap hits into
/// count-ordered worklists. Missing entries come first in
/// `missing_by_use` order: highest count is the next real
/// implementation to build.
pub fn census_from_core(core: &BridgeCore) -> (Vec<CensusEntry>, Vec<(String, u64)>) {
    let counts: HashMap<(String, String, bool), u64> = core
        .dispatch_counts
        .iter()
        .map(|((class_id, selector_id, ok), count)| {
            (
                (
                    core.intern_name(*class_id).to_string(),
                    core.intern_name(*selector_id).to_string(),
                    *ok,
                ),
                *count,
            )
        })
        .collect();
    let mut census: Vec<CensusEntry> = counts
        .into_iter()
        .map(|((class, selector, implemented), count)| CensusEntry {
            class,
            selector,
            count,
            implemented,
        })
        .collect();
    census.sort_by(|a, b| b.count.cmp(&a.count).then(a.selector.cmp(&b.selector)));
    let mut traps: Vec<(String, u64)> = core
        .bulk_trap_hits
        .iter()
        .map(|(name, count)| (name.clone(), *count))
        .collect();
    traps.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    (census, traps)
}

/// The missing-by-use worklist: unimplemented selectors and
/// trapped symbols, most-used first.
pub fn missing_by_use(census: &[CensusEntry], traps: &[(String, u64)]) -> Vec<(String, u64)> {
    let mut out: Vec<(String, u64)> = census
        .iter()
        .filter(|entry| !entry.implemented)
        .map(|entry| (format!("[{} {}]", entry.class, entry.selector), entry.count))
        .collect();
    out.extend(traps.iter().cloned());
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framework_prefixes_classify() {
        let probe = CoverageProbe::new().unwrap();
        assert_eq!(class_framework(&probe, "WKWebView"), "WebKit");
        assert_eq!(class_framework(&probe, "AVPlayer"), "AVFoundation");
        assert_eq!(class_framework(&probe, "CAGradientLayer"), "QuartzCore");
        assert_eq!(class_framework(&probe, "SKPaymentQueue"), "StoreKit");
        assert_eq!(class_framework(&probe, "SKNode"), "SpriteKit");
        assert_eq!(class_framework(&probe, "UILabel"), "UIKit");
        assert_eq!(class_framework(&probe, "NSString"), "Foundation");
        assert_eq!(class_framework(&probe, "ZZWidget"), "Other");
    }

    #[test]
    fn coverage_classifies_real_and_bulk_symbols() {
        let mut probe = CoverageProbe::new().unwrap();
        assert!(probe.symbol_real("_objc_msgSend"));
        assert!(probe.symbol_real("_UIApplicationMain"));
        assert!(probe.symbol_real("_OBJC_CLASS_$_UILabel"));
        assert!(!probe.symbol_real("_definitely_not_a_real_symbol_xyz"));
        assert!(probe.class_routed("UILabel"));
        assert!(!probe.class_routed("AVPlayer"));
        assert!(probe.selector_covered("UILabel", "setText:"));
        assert!(probe.selector_covered("NSObject", "description"));
        assert!(!probe.selector_covered("AVPlayer", "play"));
    }

    use ipa_loader::audit::{Reexport, UndefinedSymbol};

    fn img(
        name: &str,
        install_name: Option<&str>,
        defined: &[&str],
        reexports: Vec<Reexport>,
        undefined: Vec<(&str, &str, bool)>,
    ) -> ImageAudit {
        ImageAudit {
            image_name: name.to_string(),
            install_name: install_name.map(str::to_string),
            defined_symbols: defined.iter().map(|s| s.to_string()).collect(),
            reexports,
            undefined: undefined
                .into_iter()
                .map(|(name, library, weak)| UndefinedSymbol {
                    name: name.to_string(),
                    library: library.to_string(),
                    weak,
                })
                .collect(),
            ..Default::default()
        }
    }

    fn closure(images: Vec<ImageAudit>, real: &[&str]) -> ClosureReport {
        let audit = IpaAudit {
            bundle_id: "com.example.app".to_string(),
            bundle_name: "Example".to_string(),
            version: "1.0".to_string(),
            images,
        };
        let real: Vec<String> = real.iter().map(|s| s.to_string()).collect();
        closure_report_with(&audit, &mut |name| real.iter().any(|r| r == name))
    }

    fn route_of<'a>(report: &'a ClosureReport, name: &str) -> &'a ClosureSymbol {
        report
            .symbols
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("{name} in closure symbols"))
    }

    #[test]
    fn closure_classifies_every_route_and_dedupes() {
        let report = closure(
            vec![
                img(
                    "Example",
                    None,
                    &[],
                    vec![],
                    vec![
                        ("_guest_fn", "@rpath/Kit.framework/Kit", false),
                        (
                            "_real_fn",
                            "/System/Library/Frameworks/UIKit.framework/UIKit",
                            false,
                        ),
                        ("_weak_fn", "/usr/lib/libSystem.B.dylib", true),
                        ("_hole_fn", "/usr/lib/libSystem.B.dylib", false),
                        // Same (name, library) as Kit's import
                        // below: counted once in closure totals.
                        (
                            "_real_fn",
                            "/System/Library/Frameworks/UIKit.framework/UIKit",
                            false,
                        ),
                    ],
                ),
                img(
                    "Kit.framework",
                    Some("@rpath/Kit.framework/Kit"),
                    &["_guest_fn"],
                    vec![],
                    vec![(
                        "_real_fn",
                        "/System/Library/Frameworks/UIKit.framework/UIKit",
                        false,
                    )],
                ),
            ],
            &["_real_fn"],
        );

        assert_eq!(
            route_of(&report, "_guest_fn").route,
            ProviderRoute::GuestProvided
        );
        assert_eq!(
            route_of(&report, "_guest_fn").provider.as_deref(),
            Some("Kit.framework")
        );
        assert_eq!(route_of(&report, "_real_fn").route, ProviderRoute::Real);
        assert_eq!(route_of(&report, "_weak_fn").route, ProviderRoute::WeakZero);
        assert_eq!(route_of(&report, "_hole_fn").route, ProviderRoute::BulkTrap);

        // 6 imports across images, 4 deduplicated symbols.
        assert_eq!(report.images[0].symbols.len(), 5);
        assert_eq!(report.images[1].symbols.len(), 1);
        assert_eq!(report.summary.total(), 4);
        assert_eq!(report.summary.guest_provided, 1);
        assert_eq!(report.summary.weak_zero, 1);
        assert_eq!(report.summary.real, 1);
        assert_eq!(report.summary.bulk_trap, 1);
        assert_eq!(report.summary.percent(ProviderRoute::BulkTrap), 25.0);
        assert_eq!(report.summary.satisfied_percent(), 75.0);
        assert_eq!(
            route_of(&report, "_real_fn").importers,
            vec!["Example".to_string(), "Kit.framework".to_string()]
        );

        // Per-library totals over the deduplicated set.
        let libsystem = report
            .libraries
            .iter()
            .find(|l| l.library == "/usr/lib/libSystem.B.dylib")
            .unwrap();
        assert_eq!(libsystem.weak_zero, 1);
        assert_eq!(libsystem.bulk_trap, 1);
        assert_eq!(libsystem.total(), 2);
        let kit = report
            .libraries
            .iter()
            .find(|l| l.library == "@rpath/Kit.framework/Kit")
            .unwrap();
        assert_eq!(kit.guest_provided, 1);
        assert_eq!(
            report.libraries.iter().map(|l| l.total()).sum::<usize>(),
            report.summary.total()
        );
    }

    #[test]
    fn closure_precedence_follows_the_named_library() {
        // Both guest and runtime provide _both: the ordinal
        // names the guest library, so GuestProvided wins.
        // _sys_only is defined by the guest too, but the
        // ordinal names a system library the runtime
        // provides: Real wins, the guest definition is not
        // consulted. _guest_missing names the guest library
        // but is only in the runtime: two-level bind cannot
        // be rescued, so it is the hole. _elsewhere names a
        // system library, is defined only by the guest, and
        // the runtime lacks it: also the hole.
        let report = closure(
            vec![
                img(
                    "Example",
                    None,
                    &[],
                    vec![],
                    vec![
                        ("_both", "@rpath/Kit.framework/Kit", false),
                        ("_sys_only", "/usr/lib/libSystem.B.dylib", false),
                        ("_guest_missing", "@rpath/Kit.framework/Kit", false),
                        ("_elsewhere", "/usr/lib/libSystem.B.dylib", false),
                    ],
                ),
                img(
                    "Kit.framework",
                    Some("@rpath/Kit.framework/Kit"),
                    &["_both", "_sys_only", "_elsewhere"],
                    vec![],
                    vec![],
                ),
            ],
            &["_both", "_sys_only", "_guest_missing"],
        );
        assert_eq!(
            route_of(&report, "_both").route,
            ProviderRoute::GuestProvided
        );
        assert_eq!(route_of(&report, "_sys_only").route, ProviderRoute::Real);
        assert_eq!(
            route_of(&report, "_guest_missing").route,
            ProviderRoute::BulkTrap
        );
        assert_eq!(
            route_of(&report, "_elsewhere").route,
            ProviderRoute::BulkTrap
        );
    }

    #[test]
    fn closure_weak_zero_only_when_every_importer_is_weak() {
        let report = closure(
            vec![
                img(
                    "Example",
                    None,
                    &[],
                    vec![],
                    vec![
                        ("_mixed", "/usr/lib/libSystem.B.dylib", true),
                        ("_all_weak", "/usr/lib/libSystem.B.dylib", true),
                        ("_weak_guest", "@rpath/Kit.framework/Kit", true),
                        ("_weak_real", "/usr/lib/libSystem.B.dylib", true),
                    ],
                ),
                img(
                    "Kit.framework",
                    Some("@rpath/Kit.framework/Kit"),
                    &["_weak_guest"],
                    vec![],
                    vec![
                        ("_mixed", "/usr/lib/libSystem.B.dylib", false),
                        ("_all_weak", "/usr/lib/libSystem.B.dylib", true),
                    ],
                ),
            ],
            &["_weak_real"],
        );
        // One strong importer: the hole, not weak-zero.
        let mixed = route_of(&report, "_mixed");
        assert_eq!(mixed.route, ProviderRoute::BulkTrap);
        assert!(!mixed.weak);
        assert_eq!(
            route_of(&report, "_all_weak").route,
            ProviderRoute::WeakZero
        );
        // Weak with a provider binds the provider, not zero.
        assert_eq!(
            route_of(&report, "_weak_guest").route,
            ProviderRoute::GuestProvided
        );
        assert_eq!(route_of(&report, "_weak_real").route, ProviderRoute::Real);
    }

    #[test]
    fn closure_follows_reexport_chains() {
        let report = closure(
            vec![
                img(
                    "Example",
                    None,
                    &[],
                    vec![],
                    vec![
                        ("_forwarded", "@rpath/Kit.framework/Kit", false),
                        ("_to_system", "@rpath/Kit.framework/Kit", false),
                        ("_to_missing", "@rpath/Kit.framework/Kit", false),
                    ],
                ),
                img(
                    "Kit.framework",
                    Some("@rpath/Kit.framework/Kit"),
                    &[],
                    vec![
                        Reexport {
                            name: "_forwarded".to_string(),
                            library: "@rpath/Deep.framework/Deep".to_string(),
                            imported_name: "_deep_fn".to_string(),
                        },
                        Reexport {
                            name: "_to_system".to_string(),
                            library: "/usr/lib/libSystem.B.dylib".to_string(),
                            imported_name: "_real_fn".to_string(),
                        },
                        Reexport {
                            name: "_to_missing".to_string(),
                            library: "/usr/lib/libSystem.B.dylib".to_string(),
                            imported_name: "_nope".to_string(),
                        },
                    ],
                    vec![],
                ),
                img(
                    "Deep.framework",
                    Some("@rpath/Deep.framework/Deep"),
                    &["_deep_fn"],
                    vec![],
                    vec![],
                ),
            ],
            &["_real_fn"],
        );
        let forwarded = route_of(&report, "_forwarded");
        assert_eq!(forwarded.route, ProviderRoute::GuestProvided);
        assert_eq!(forwarded.provider.as_deref(), Some("Deep.framework"));
        // Re-exported to a system library: runtime rules on
        // the imported name.
        assert_eq!(route_of(&report, "_to_system").route, ProviderRoute::Real);
        assert_eq!(
            route_of(&report, "_to_missing").route,
            ProviderRoute::BulkTrap
        );
    }

    #[test]
    fn closure_flat_and_self_ordinals_search_the_closure() {
        let report = closure(
            vec![
                img(
                    "Example",
                    None,
                    &["_own_fn"],
                    vec![],
                    vec![
                        ("_guest_fn", "ordinal 254", false),
                        ("_own_fn", "ordinal 255", false),
                        ("_nowhere", "ordinal 254", true),
                    ],
                ),
                img(
                    "Kit.framework",
                    Some("@rpath/Kit.framework/Kit"),
                    &["_guest_fn"],
                    vec![],
                    vec![],
                ),
            ],
            &[],
        );
        assert_eq!(
            route_of(&report, "_guest_fn").route,
            ProviderRoute::GuestProvided
        );
        let own = route_of(&report, "_own_fn");
        assert_eq!(own.route, ProviderRoute::GuestProvided);
        assert_eq!(own.provider.as_deref(), Some("Example"));
        assert_eq!(route_of(&report, "_nowhere").route, ProviderRoute::WeakZero);
    }

    #[test]
    fn closure_report_on_fixture_ipa() {
        const TEST_IPA: &[u8] = include_bytes!("../../../tests/fixtures/audit-app.ipa");
        let parsed = ipa_loader::parse_ipa(TEST_IPA).expect("test ipa parses");
        let audit = ipa_loader::audit::audit_ipa(&parsed);
        let report = closure_report(&audit);
        // Main imports _testkit_answer from the embedded
        // TestKit framework, which defines it: guest route,
        // not runtime coverage.
        let answer = route_of(&report, "_testkit_answer");
        assert_eq!(answer.route, ProviderRoute::GuestProvided);
        assert_eq!(answer.provider.as_deref(), Some("TestKit.framework"));
        assert_eq!(report.summary.total(), report.symbols.len());
        assert!(report.summary.guest_provided >= 1);
        assert_eq!(
            report.libraries.iter().map(|l| l.total()).sum::<usize>(),
            report.summary.total()
        );
    }

    #[test]
    fn registry_coverage_reports_frameworks() {
        let mut probe = CoverageProbe::new().unwrap();
        let coverage = registry_coverage(&mut probe);
        // The runtime union alone guarantees UIKit/Foundation
        // entries even before the SDK tables are generated.
        assert!(coverage
            .frameworks
            .iter()
            .any(|f| f.framework == "UIKit" && f.total() > 0));
        assert!(coverage
            .frameworks
            .iter()
            .any(|f| f.framework == "Foundation" && f.total() > 0));
        assert!(coverage.overall_real_percent > 0.0);
        assert!(coverage.overall_real_percent <= 100.0);
        let uikit = coverage
            .frameworks
            .iter()
            .find(|f| f.framework == "UIKit")
            .unwrap();
        assert!(uikit.classes_real > 0);
        assert!(uikit.selectors_real > 0);
    }
}
