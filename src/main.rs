
use serde_yaml_ng;


mod data;

fn main() {
    let json_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test_data/general_data.json");
    let json_file = std::fs::read_to_string(&json_path).expect("failed to read general_data.json");
    let json_resume: data::Resume = serde_json::from_str(&json_file).expect("failed to deserialize JSON");
    println!("=== JSON ===\n{:#?}", json_resume);

    let yaml_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test_data/general_data.yml");
    let yaml_file = std::fs::read_to_string(&yaml_path).expect("failed to read general_data.yml");
    let yaml_resume: data::Resume = serde_yaml_ng::from_str(&yaml_file).expect("failed to deserialize YAML");
    println!("=== YAML ===\n{:#?}", yaml_resume);
}
