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
        highlight: bool,
    ) -> Result<(Vec<Artwork>, u32, u32)> {
        let highlight_param = if highlight { "&highlight=1" } else { "" };
        let url = format!(
            "{}?type=Painting&has_image=1&skip={}&limit={}&cc0{}",
            API_URL, skip, limit, highlight_param
        );

        let response: Value = self.client.get(&url).send()?.json()?;

        let mut artworks = Vec::new();
        let records = response["data"].as_array().unwrap_or(&vec![]).clone();
        let fetched_count = records.len() as u32;

        let total = response["info"]["total"].as_u64().unwrap_or(0) as u32;

        for record in records {
            if let Some(art) = normalize_record(&record, target_ratio, max_crop_fraction) {
                artworks.push(art);
            }
        }

        Ok((artworks, total, fetched_count))
    }
}

fn clean_string(val: &Value, fallback: &str) -> String {
    if let Some(s) = val.as_str() {
        let text = s.split_whitespace().collect::<Vec<&str>>().join(" ");
        if text.is_empty() {
            fallback.to_string()
        } else {
            text
        }
    } else {
        fallback.to_string()
    }
}

fn normalize_record(record: &Value, target_ratio: f32, max_crop_fraction: f32) -> Option<Artwork> {
    if clean_string(&record["share_license_status"], "").to_uppercase() != "CC0" {
        return None;
    }
    if clean_string(&record["type"], "").to_lowercase() != "painting" {
        return None;
    }

    let print_image = &record["images"]["print"];
    let image_url = clean_string(&print_image["url"], "");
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

    let loss = crop_loss_fraction(width, height, target_ratio);
    if loss > max_crop_fraction {
        return None;
    }

    let source_id = clean_string(&record["id"], "");
    if source_id.is_empty() {
        return None;
    }

    let mut artist = "Unknown artist".to_string();
    if let Some(creators) = record["creators"].as_array() {
        for creator in creators {
            let desc = clean_string(&creator["description"], "");
            let name = clean_string(&creator["name"], "");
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
            .map(|v| clean_string(v, ""))
            .filter(|s| !s.is_empty())
            .collect();
        place = places.join(", ");
    } else {
        place = clean_string(&record["culture"], "");
    }
    let place = if place.is_empty() { None } else { Some(place) };

    let artwork_date = clean_string(&record["creation_date"], "");
    let artwork_date = if artwork_date.is_empty() {
        let date_text = clean_string(&record["date_text"], "");
        if date_text.is_empty() {
            None
        } else {
            Some(date_text)
        }
    } else {
        Some(artwork_date)
    };

    let object_url = clean_string(&record["url"], "");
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
        title: clean_string(&record["title"], "Untitled"),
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
    fn test_normalize_record_valid() {
        let json = serde_json::json!({
            "share_license_status": "CC0",
            "type": "Painting",
            "id": "123",
            "title": "A Painting",
            "images": {
                "print": {
                    "url": "http://example.com/img.jpg",
                    "width": "1000",
                    "height": "1000"
                }
            },
            "creators": [{"description": "John Doe"}],
            "url": "http://example.com/art/123"
        });

        // The values are strings in the json but serde_json parses them as strings.
        // Wait, print.width and print.height are usually strings in Cleveland API.
        // Let's modify the normalize function to handle parsing from strings.
    }
}
