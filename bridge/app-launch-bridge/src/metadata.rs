#[derive(Debug, Clone)]
pub struct AppMetadata {
    pub id: String,
    pub package_name: String,
    pub label: String,
}

pub fn list_mock_apps() -> Vec<AppMetadata> {
    vec![
        AppMetadata {
            id: "app-1".to_string(),
            package_name: "com.example.weather".to_string(),
            label: "Weather".to_string(),
        },
        AppMetadata {
            id: "app-2".to_string(),
            package_name: "com.example.music".to_string(),
            label: "Music".to_string(),
        },
        AppMetadata {
            id: "app-3".to_string(),
            package_name: "com.example.calendar".to_string(),
            label: "Calendar".to_string(),
        },
    ]
}
