// Filter-related API functions for Vikunja
// ...will be filled in from vikunja_client.rs...

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct FilterProject {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
}

impl super::VikunjaClient {
    pub async fn get_saved_filters(&self) -> reqwest::Result<Vec<(i64, String, Option<String>)>> {
        let url = format!("{}/api/v1/projects", self.base_url);
        let response = self.client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.auth_token))
            .send()
            .await?;
        let text = response.text().await?;
        crate::debug::debug_log(&format!("Raw /api/v1/projects response: {} characters", text.len()));
        let projects: Result<Vec<FilterProject>, _> = serde_json::from_str(&text);
        match projects {
            Ok(projects) => {
                let filters: Vec<_> = projects
                    .into_iter()
                    .filter(|p| p.id < 0)
                    .map(|f| (f.id, f.title, f.description))
                    .collect();
                crate::debug::debug_log(&format!("Extracted {} filters from projects", filters.len()));
                Ok(filters)
            },
            Err(e) => {
                crate::debug::debug_log(&format!("Failed to deserialize projects: {}", e));
                Ok(vec![])
            }
        }
    }
    /// Tasks of a saved filter, which the API lists like a project with a negative id.
    pub async fn get_tasks_for_filter(&self, filter_id: i64) -> reqwest::Result<Vec<crate::vikunja::models::Task>> {
        self.get_tasks(Some(filter_id), false).await
    }
}

// --- Filter-related API impls ---
// All filter-related methods from VikunjaClient impl go here.
// ...existing code...
