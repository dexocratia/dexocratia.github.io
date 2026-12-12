use wasm_bindgen::prelude::*;
use serde::Serialize;

#[derive(Serialize, Clone)]
struct Cue {
    start: f64,
    end: f64,
    text: String,
}

fn timestamp(value: &str) -> Option<f64> {
    let value = value.trim().replace(',', ".");
    let parts: Vec<&str> = value.split(':').collect();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [m, s] => (0.0, m.parse::<f64>().ok()?, s.parse::<f64>().ok()?),
        [h, m, s] => (h.parse::<f64>().ok()?, m.parse::<f64>().ok()?, s.parse::<f64>().ok()?),
        _ => return None,
    };
    Some(hours * 3600.0 + minutes * 60.0 + seconds)
}

fn parse(input: &str) -> Vec<Cue> {
    let normalized = input.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
    let mut cues = Vec::new();
    let blocks: Vec<&str> = normalized.split("\n\n").collect();

    for block in blocks {
        let lines: Vec<&str> = block.lines().collect();
        let Some(time_index) = lines.iter().position(|line| line.contains("-->")) else { continue };
        let timing: Vec<&str> = lines[time_index].split("-->").collect();
        if timing.len() != 2 { continue; }
        let start_text = timing[0].split_whitespace().next().unwrap_or("");
        let end_text = timing[1].split_whitespace().next().unwrap_or("");
        let (Some(start), Some(end)) = (timestamp(start_text), timestamp(end_text)) else { continue };
        if end <= start { continue; }
        let text = lines.iter().skip(time_index + 1).copied().collect::<Vec<_>>().join("\n").trim().to_string();
        if !text.is_empty() {
            cues.push(Cue { start, end, text });
        }
    }
    cues
}

#[wasm_bindgen]
pub fn parse_vtt(input: &str) -> Result<String, JsValue> {
    let cues = parse(input);
    if cues.is_empty() {
        return Err(JsValue::from_str("No valid WebVTT subtitle cues were found."));
    }
    serde_json::to_string(&cues).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn search_vtt(input: &str, query: &str) -> Result<String, JsValue> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Ok("[]".to_string());
    }
    let matches: Vec<Cue> = parse(input).into_iter()
        .filter(|cue| cue.text.to_lowercase().contains(&query))
        .collect();
    serde_json::to_string(&matches).map_err(|e| JsValue::from_str(&e.to_string()))
}
