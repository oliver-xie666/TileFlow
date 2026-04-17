use app_launch_bridge::AppMetadata;

#[derive(Debug, Clone)]
pub struct UiAppModel {
    pub id: String,
    pub package_name: String,
    pub label: String,
}

pub fn build_ui_apps(apps: &[AppMetadata]) -> Vec<UiAppModel> {
    apps
        .iter()
        .map(|app| UiAppModel {
            id: app.id.clone(),
            package_name: app.package_name.clone(),
            label: app.label.clone(),
        })
        .collect()
}
