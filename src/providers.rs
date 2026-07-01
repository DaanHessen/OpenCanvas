use crate::database::Artwork;
use crate::selection::crop_loss_fraction;
use anyhow::Result;
use reqwest::blocking::Client;
use serde_json::Value;

const API_URL: &str = "https://openaccess-api.clevelandart.org/api/artworks/";
const USER_AGENT: &str = "OpenCanvas/0.1 (+https://github.com/DaanHessen/OpenCanvas)";

pub struct ClevelandProvider {
    client: Client,
}

impl ClevelandProvider {
    pub fn new() -> Result<Self> {
        let client = Client::builder().user_agent(USER_AGENT).build()?;
        Ok(Self { client })
    }

    pub fn fetch_page(
        &self,
        skip: u32,
        limit: u32,
        target_ratio: f32,
        max_crop_fraction: f32,
        ignore_aspect_ratio: bool,
        extra_query: &str,
    ) -> Result<(Vec<Artwork>, u32, u32)> {
        let mut url = format!(
            "{}?type=Painting&has_image=1&cc0=1&skip={}&limit={}",
            API_URL, skip, limit
        );
        if !extra_query.is_empty() {
            url.push('&');
            url.push_str(extra_query);
        }

        let response: Value = self.client.get(&url).send()?.json()?;

        let mut artworks = Vec::new();
        let records = response["data"].as_array().unwrap_or(&vec![]).clone();
        let fetched_count = records.len() as u32;

        let total = response["info"]["total"].as_u64().unwrap_or(0) as u32;

        for record in records {
            if let Some(art) =
                normalize_record(&record, target_ratio, max_crop_fraction, ignore_aspect_ratio)
            {
                artworks.push(art);
            }
        }

        Ok((artworks, total, fetched_count))
    }
}

/// Extract a string from a JSON value, handling strings, numbers, and booleans.
/// Falls back to `fallback` if the value is null, an object, or an array.
fn value_to_string(val: &Value, fallback: &str) -> String {
    match val {
        Value::String(s) => {
            let text = s.split_whitespace().collect::<Vec<&str>>().join(" ");
            if text.is_empty() {
                fallback.to_string()
            } else {
                text
            }
        }
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => fallback.to_string(),
    }
}

fn normalize_record(
    record: &Value,
    target_ratio: f32,
    max_crop_fraction: f32,
    ignore_aspect_ratio: bool,
) -> Option<Artwork> {
    if value_to_string(&record["share_license_status"], "")
        .to_uppercase()
        != "CC0"
    {
        return None;
    }
    if value_to_string(&record["type"], "").to_lowercase() != "painting" {
        return None;
    }

    let print_image = &record["images"]["print"];
    let image_url = value_to_string(&print_image["url"], "");
    if image_url.is_empty() {
        return None;
    }

    let width = match &print_image["width"] {
        Value::String(s) => s.parse::<u32>().unwrap_or(0),
        Value::Number(n) => n.as_u64().unwrap_or(0) as u32,
        _ => 0,
    };
    let height = match &print_image["height"] {
        Value::String(s) => s.parse::<u32>().unwrap_or(0),
        Value::Number(n) => n.as_u64().unwrap_or(0) as u32,
        _ => 0,
    };

    if width == 0 || height == 0 {
        return None;
    }

    if !ignore_aspect_ratio {
        let loss = crop_loss_fraction(width, height, target_ratio);
        if loss > max_crop_fraction {
            return None;
        }
    }

    let source_id = value_to_string(&record["id"], "");
    if source_id.is_empty() {
        return None;
    }

    let mut artist = "Unknown artist".to_string();
    if let Some(creators) = record["creators"].as_array() {
        for creator in creators {
            let desc = value_to_string(&creator["description"], "");
            let name = value_to_string(&creator["name"], "");
            if !desc.is_empty() {
                artist = desc;
                break;
            } else if !name.is_empty() {
                artist = name;
                break;
            }
        }
    }

    let place;
    if let Some(culture) = record["culture"].as_array() {
        let places: Vec<String> = culture
            .iter()
            .map(|v| value_to_string(v, ""))
            .filter(|s| !s.is_empty())
            .collect();
        place = places.join(", ");
    } else {
        place = value_to_string(&record["culture"], "");
    }
    let place = if place.is_empty() { None } else { Some(place) };

    let artwork_date = value_to_string(&record["creation_date"], "");
    let artwork_date = if artwork_date.is_empty() {
        let date_text = value_to_string(&record["date_text"], "");
        if date_text.is_empty() {
            None
        } else {
            Some(date_text)
        }
    } else {
        Some(artwork_date)
    };

    let object_url = value_to_string(&record["url"], "");
    let object_url = if object_url.is_empty() {
        None
    } else {
        Some(object_url)
    };

    let is_highlight = record["is_highlight"].as_bool().unwrap_or(false);

    Some(Artwork {
        key: format!("cma:{}", source_id),
        source: "cma".to_string(),
        source_id,
        title: value_to_string(&record["title"], "Untitled"),
        artist,
        artwork_date,
        place,
        museum: "Cleveland Museum of Art".to_string(),
        object_url,
        image_url,
        local_path: None,
        source_width: Some(width),
        source_height: Some(height),
        file_bytes: None,
        is_highlight,
        downloaded_at: None,
        last_used: None,
        use_count: 0,
        broken: false,
        excluded: false,
        error: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_record_with_numeric_id() {
        let json = serde_json::json!({
            "share_license_status": "CC0",
            "type": "Painting",
            "id": 94979,
            "title": "Nathaniel Hurd",
            "images": {
                "print": {
                    "url": "https://example.com/img.jpg",
                    "width": "3400",
                    "height": "2000"
                }
            },
            "creators": [{"description": "John Singleton Copley (American, 1738-1815)"}],
            "url": "https://clevelandart.org/art/94979"
        });

        let result = normalize_record(&json, 16.0 / 9.0, 0.30, false);
        assert!(result.is_some(), "Should accept a painting with numeric id");
        let art = result.unwrap();
        assert_eq!(art.source_id, "94979");
        assert_eq!(art.title, "Nathaniel Hurd");
    }

    #[test]
    fn test_value_to_string_handles_types() {
        assert_eq!(value_to_string(&Value::from("hello"), ""), "hello");
        assert_eq!(value_to_string(&Value::from(12345), ""), "12345");
        assert_eq!(value_to_string(&Value::from(true), ""), "true");
        assert_eq!(value_to_string(&Value::Null, "fallback"), "fallback");
    }
}
