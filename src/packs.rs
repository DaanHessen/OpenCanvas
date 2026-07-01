/// Built-in painting pack definitions.
/// Each pack maps to Cleveland Museum of Art API query parameters.

#[derive(Debug, Clone)]
pub struct Pack {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Extra query parameters appended to the API URL (e.g. "q=landscape")
    pub query_params: &'static str,
}

pub const PACKS: &[Pack] = &[
    Pack {
        id: "random",
        name: "Random",
        description: "All CC0 paintings, no filter",
        query_params: "",
    },
    Pack {
        id: "landscapes",
        name: "Landscapes",
        description: "Scenic views, vistas, and countryside",
        query_params: "q=landscape",
    },
    Pack {
        id: "portraits",
        name: "Portraits",
        description: "Portraits of people throughout history",
        query_params: "q=portrait",
    },
    Pack {
        id: "dark-moody",
        name: "Dark & Moody",
        description: "Night scenes, dark tones, and atmospheric works",
        query_params: "q=night",
    },
    Pack {
        id: "nature",
        name: "Nature",
        description: "Natural world, animals, and organic scenes",
        query_params: "q=nature",
    },
    Pack {
        id: "flowers",
        name: "Flowers",
        description: "Floral arrangements, gardens, and botanical art",
        query_params: "q=flower",
    },
    Pack {
        id: "sea",
        name: "Sea & Water",
        description: "Oceans, rivers, boats, and maritime scenes",
        query_params: "q=sea",
    },
    Pack {
        id: "american",
        name: "American",
        description: "American painting and sculpture collection",
        query_params: "department=American+Painting+and+Sculpture",
    },
    Pack {
        id: "european-classic",
        name: "European Classic",
        description: "European old masters and classical works",
        query_params: "department=European+Painting+and+Sculpture",
    },
    Pack {
        id: "modern",
        name: "Modern",
        description: "Modern European painting and sculpture",
        query_params: "department=Modern+European+Painting+and+Sculpture",
    },
    Pack {
        id: "medieval",
        name: "Medieval",
        description: "Medieval and early Christian art",
        query_params: "department=Medieval+Art",
    },
    Pack {
        id: "still-life",
        name: "Still Life",
        description: "Classical still life compositions with objects, food, and flowers",
        query_params: "q=still+life",
    },
    Pack {
        id: "biblical",
        name: "Biblical & Religious",
        description: "Biblical scenes, saints, and religious paintings",
        query_params: "q=biblical",
    },
    Pack {
        id: "renaissance",
        name: "Renaissance",
        description: "Works created before 1600",
        query_params: "created_before=1600",
    },
    Pack {
        id: "impressionist",
        name: "Impressionist",
        description: "Impressionist and post-impressionist works (1850+)",
        query_params: "created_after=1850&department=Modern+European+Painting+and+Sculpture",
    },
];

/// Look up a pack by ID (case-insensitive).
pub fn get_pack(id: &str) -> Option<&'static Pack> {
    let id_lower = id.to_lowercase();
    PACKS.iter().find(|p| p.id == id_lower)
}

/// Parse a comma-separated pack string (e.g. "landscapes,portraits") into packs.
/// Returns the matching packs and any IDs that weren't found.
pub fn parse_packs(pack_str: &str) -> (Vec<&'static Pack>, Vec<String>) {
    let mut found = Vec::new();
    let mut not_found = Vec::new();

    for id in pack_str.split(',').map(|s| s.trim()) {
        if id.is_empty() {
            continue;
        }
        if let Some(pack) = get_pack(id) {
            found.push(pack);
        } else {
            not_found.push(id.to_string());
        }
    }

    (found, not_found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_pack() {
        assert!(get_pack("random").is_some());
        assert!(get_pack("landscapes").is_some());
        assert!(get_pack("nonexistent").is_none());
    }

    #[test]
    fn test_parse_packs() {
        let (found, not_found) = parse_packs("landscapes,portraits");
        assert_eq!(found.len(), 2);
        assert!(not_found.is_empty());

        let (found, not_found) = parse_packs("landscapes,bogus");
        assert_eq!(found.len(), 1);
        assert_eq!(not_found, vec!["bogus"]);
    }

    #[test]
    fn test_all_packs_have_unique_ids() {
        let mut ids: Vec<&str> = PACKS.iter().map(|p| p.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), PACKS.len());
    }
}
