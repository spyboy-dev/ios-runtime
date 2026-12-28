//! UniformTypeIdentifiers: `UTType` (gate widening 390).
//!
//! The identifier and any declared supertype are held real.
//! Conformance walks a small built-in hierarchy for the
//! well-known public types plus the declared supertype chain;
//! unknown identifiers conform only to themselves and to a
//! supertype declared at creation. No system type database
//! is faked: filename extension and MIME type answer only
//! for the well-known types below, nil elsewhere.

/// A `UTType`: identifier plus optional declared supertype.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UTType {
    identifier: String,
    supertype: Option<Box<UTType>>,
    declared: bool,
}

fn well_known_parent(identifier: &str) -> Option<&'static str> {
    Some(match identifier {
        "public.item" => return None,
        "public.data" | "public.content" => "public.item",
        "public.image" | "public.text" | "public.audio"
        | "public.movie" | "public.archive" => "public.data",
        "public.jpeg" | "public.png" | "public.heic"
        | "public.tiff" | "public.gif" => "public.image",
        "public.plain-text" | "public.json" | "public.xml"
        | "public.html" => "public.text",
        "public.mpeg-4" | "com.apple.quicktime-movie" => {
            "public.movie"
        }
        "public.zip-archive" => "public.archive",
        "public.mp3" | "public.mpeg-4-audio" => "public.audio",
        "public.folder" | "public.directory" => "public.item",
        "public.url" => "public.data",
        _ => return None,
    })
}

impl UTType {
    pub fn new() -> Self {
        Self {
            identifier: String::new(),
            supertype: None,
            declared: false,
        }
    }

    pub fn with_identifier(identifier: &str) -> Self {
        Self {
            identifier: identifier.to_string(),
            supertype: None,
            declared: well_known_parent(identifier).is_some()
                || identifier == "public.item",
        }
    }

    pub fn exported(identifier: &str, supertype: Option<UTType>) -> Self {
        Self {
            identifier: identifier.to_string(),
            supertype: supertype.map(Box::new),
            declared: true,
        }
    }

    pub fn imported(identifier: &str, supertype: Option<UTType>) -> Self {
        Self::exported(identifier, supertype)
    }

    pub fn identifier(&self) -> &str {
        &self.identifier
    }

    pub fn is_declared(&self) -> bool {
        self.declared
    }

    pub fn is_dynamic(&self) -> bool {
        self.identifier.starts_with("dyn.")
    }

    pub fn is_public_type(&self) -> bool {
        self.identifier.starts_with("public.")
    }

    pub fn conforms_to(&self, other: &UTType) -> bool {
        if self.identifier == other.identifier {
            return !self.identifier.is_empty();
        }
        if let Some(parent) = &self.supertype {
            if parent.conforms_to(other) {
                return true;
            }
        }
        let mut current = self.identifier.as_str();
        while let Some(parent) = well_known_parent(current) {
            if parent == other.identifier {
                return true;
            }
            current = parent;
        }
        false
    }

    pub fn is_subtype_of(&self, other: &UTType) -> bool {
        self.identifier != other.identifier && self.conforms_to(other)
    }

    pub fn is_supertype_of(&self, other: &UTType) -> bool {
        other.is_subtype_of(self)
    }

    pub fn supertypes(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(parent) = &self.supertype {
            out.push(parent.identifier.clone());
            out.extend(parent.supertypes());
        }
        let mut current = self.identifier.as_str();
        while let Some(parent) = well_known_parent(current) {
            if !out.iter().any(|p| p == parent) {
                out.push(parent.to_string());
            }
            current = parent;
        }
        out
    }

    pub fn preferred_filename_extension(&self) -> Option<&'static str> {
        Some(match self.identifier.as_str() {
            "public.jpeg" => "jpg",
            "public.png" => "png",
            "public.heic" => "heic",
            "public.gif" => "gif",
            "public.plain-text" => "txt",
            "public.json" => "json",
            "public.xml" => "xml",
            "public.html" => "html",
            "public.zip-archive" => "zip",
            "public.mp3" => "mp3",
            "public.mpeg-4" => "mp4",
            _ => return None,
        })
    }

    pub fn preferred_mime_type(&self) -> Option<&'static str> {
        Some(match self.identifier.as_str() {
            "public.jpeg" => "image/jpeg",
            "public.png" => "image/png",
            "public.heic" => "image/heic",
            "public.gif" => "image/gif",
            "public.plain-text" => "text/plain",
            "public.json" => "application/json",
            "public.xml" => "application/xml",
            "public.html" => "text/html",
            "public.zip-archive" => "application/zip",
            "public.mp3" => "audio/mpeg",
            "public.mpeg-4" => "video/mp4",
            _ => return None,
        })
    }

    pub fn description(&self) -> String {
        format!("<UTType: {}>", self.identifier)
    }
}

impl Default for UTType {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uttype_holds_real_values() {
        let jpeg = UTType::with_identifier("public.jpeg");
        assert_eq!(jpeg.identifier(), "public.jpeg");
        assert!(jpeg.is_declared());
        assert!(jpeg.is_public_type());
        assert!(!jpeg.is_dynamic());
        let image = UTType::with_identifier("public.image");
        let data = UTType::with_identifier("public.data");
        assert!(jpeg.conforms_to(&image));
        assert!(jpeg.conforms_to(&data));
        assert!(jpeg.conforms_to(&jpeg));
        assert!(jpeg.is_subtype_of(&image));
        assert!(image.is_supertype_of(&jpeg));
        assert!(!image.conforms_to(&jpeg));
        assert_eq!(jpeg.preferred_filename_extension(), Some("jpg"));
        assert_eq!(jpeg.preferred_mime_type(), Some("image/jpeg"));
        assert_eq!(
            jpeg.supertypes(),
            vec!["public.image", "public.data", "public.item"]
        );

        let custom = UTType::exported(
            "com.example.thing",
            Some(UTType::with_identifier("public.data")),
        );
        assert!(custom.is_declared());
        assert!(!custom.is_public_type());
        assert!(custom.conforms_to(&data));
        assert_eq!(custom.preferred_filename_extension(), None);

        let dynamic = UTType::with_identifier("dyn.00000001");
        assert!(dynamic.is_dynamic());
        assert!(!dynamic.is_declared());

        let empty = UTType::new();
        assert_eq!(empty.identifier(), "");
        assert!(!empty.conforms_to(&data));
        assert!(jpeg.description().contains("public.jpeg"));
    }
}
