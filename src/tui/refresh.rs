// Loading tasks from the API: background refresh and reload after a change

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use crate::tui::app::state::App;
use crate::vikunja_client::VikunjaClient;

/// How long a selection has to stay before its details are loaded, so that scrolling
/// through the list does not request every task on the way.
const DETAILS_DELAY: Duration = Duration::from_millis(120);

/// Refetches at most this often when tasks are changed locally while a refresh runs.
const MAX_ATTEMPTS: u32 = 3;

/// Refreshes the current view in the background. The comments of the selected task follow
/// once the tasks are in. Does nothing while another refresh runs. Success is only
/// announced when the user asked for the refresh.
pub fn start_refresh(app_guard: &mut App, app: &Arc<Mutex<App>>, client: &Arc<Mutex<VikunjaClient>>, announce: bool) {
    if app_guard.refreshing {
        return;
    }
    app_guard.refreshing = true;
    tokio::spawn(refresh(app.clone(), client.clone(), announce));
}

/// Loads only what the current view shows: the saved filter, the selected project or all
/// projects, and done tasks only when the view includes them.
pub async fn refresh(app: Arc<Mutex<App>>, client: Arc<Mutex<VikunjaClient>>, announce: bool) {
    let api = client.lock().await.clone();
    let mut attempt = 0;
    loop {
        attempt += 1;
        let (filter, project, open_only, changes) = {
            let mut app = app.lock().await;
            app.refresh_requested = false;
            (app.current_filter_id, app.current_project_id, app.shows_open_tasks_only(), app.local_changes)
        };
        let result = match (filter, project) {
            (Some(filter_id), _) => api.get_tasks_for_filter(filter_id).await.map(|tasks| (tasks, None)),
            (None, Some(_)) => api.get_tasks(project, open_only).await.map(|tasks| (tasks, None)),
            (None, None) => tokio::try_join!(api.get_tasks(None, open_only), api.get_project_maps())
                .map(|(tasks, projects)| (tasks, Some(projects))),
        };

        // These dialogs act on the selected task: do not change the list under them
        while app.lock().await.dialog_uses_selection() {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        let mut app_guard = app.lock().await;
        match result {
            Ok((tasks, projects)) => {
                if app_guard.local_changes != changes && attempt < MAX_ATTEMPTS {
                    continue; // the response may predate the change
                }
                if let Some((project_map, project_colors)) = projects {
                    app_guard.project_map = project_map;
                    app_guard.project_colors = project_colors;
                }
                match filter {
                    Some(filter_id) => app_guard.apply_refreshed_filter(filter_id, tasks),
                    None => app_guard.apply_refreshed_tasks(project, open_only, tasks),
                }
                if app_guard.refresh_requested || app_guard.needs_done_tasks() {
                    continue; // the view was switched meanwhile
                }
                if announce {
                    app_guard.show_toast("Refreshed!".to_string());
                }
            }
            Err(e) => {
                app_guard.mark_done_tasks_loaded(project); // no automatic retry, `r` tries again
                app_guard.show_toast(format!("Refresh failed: {}", e));
            }
        }
        app_guard.refreshing = false;
        app_guard.last_refresh = std::time::Instant::now();

        // Comments may have changed too: drop cached details, reload the selected task
        let selected_id = app_guard.get_selected_task().map(|t| t.id);
        app_guard.detailed_task_cache.retain(|id, _| Some(*id) == selected_id);
        if let Some(task_id) = selected_id {
            tokio::spawn(load_details(task_id, app.clone(), client.clone()));
        }
        return;
    }
}

/// Reloads the open tasks and the projects after a task was created or edited.
/// Keeps the current list when the request fails.
pub async fn reload_after_change(app: &mut App, client: &Arc<Mutex<VikunjaClient>>) {
    app.local_changes += 1;
    let api = client.lock().await.clone();
    match tokio::try_join!(api.get_tasks(None, true), api.get_project_maps()) {
        Ok((tasks, (project_map, project_colors))) => {
            app.project_map = project_map;
            app.project_colors = project_colors;
            app.apply_refreshed_tasks(None, true, tasks);
        }
        Err(e) => app.show_toast(format!("Saved, but reloading the tasks failed: {}", e)),
    }
}

/// Loads the selected task with comments in the background, unless it is already cached.
/// While a refresh runs, tasks go first: the refresh loads the details when it is done.
pub fn fetch_selected_task_details(app_guard: &App, app: &Arc<Mutex<App>>, client: &Arc<Mutex<VikunjaClient>>) {
    let Some(task_id) = app_guard.get_selected_task().map(|t| t.id) else { return };
    if app_guard.refreshing || app_guard.detailed_task_cache.contains_key(&task_id) {
        return;
    }
    let (app, client) = (app.clone(), client.clone());
    tokio::spawn(async move {
        tokio::time::sleep(DETAILS_DELAY).await;
        {
            let app = app.lock().await;
            let still_selected = app.get_selected_task().map(|t| t.id) == Some(task_id);
            if !still_selected || app.refreshing || app.detailed_task_cache.contains_key(&task_id) {
                return;
            }
        }
        load_details(task_id, app, client).await;
    });
}

async fn load_details(task_id: i64, app: Arc<Mutex<App>>, client: Arc<Mutex<VikunjaClient>>) {
    let api = client.lock().await.clone();
    let result = api.get_task_detailed(task_id as u64).await;
    let mut app = app.lock().await;
    match result {
        Ok(task) => app.cache_detailed_task(task),
        Err(e) => app.add_debug_message(format!("Failed to load details for task {}: {}", task_id, e)),
    }
}
