//! Refresh behaviour against a local stub of the Vikunja API

use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;
use cria::config::{CriaConfig, TaskColumn};
use cria::tui::app::state::App;
use cria::tui::app::task_filter::TaskFilter;
use cria::tui::refresh::{fetch_selected_task_details, start_refresh};
use cria::vikunja::models::Comment;
use cria::vikunja_client::VikunjaClient;
use ratatui::{backend::TestBackend, Terminal};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Mutex;

mod common;
use common::sample_task;

type Log = Arc<StdMutex<Vec<String>>>;

fn task_json(id: i64, project: i64, done: bool) -> String {
    format!(r#"{{"id":{id},"title":"Task {id}","done":{done},"project_id":{project},"is_favorite":false,"due_date":null,"start_date":null}}"#)
}

/// Project 1: open 11 and 12, done 13. Project 2: open 21. Two tasks per page.
fn answer(path: &str) -> (u16, u32, String) {
    let (route, query) = path.split_once('?').unwrap_or((path, ""));
    let route = route.trim_start_matches("/api/v1/");
    if route.ends_with("/comments") {
        return (200, 1, r#"[{"id":1,"comment":"hello"}]"#.into());
    }
    if route == "projects" {
        return (200, 1, r#"[{"id":1,"title":"One","hex_color":""},{"id":2,"title":"Two","hex_color":""}]"#.into());
    }
    if let Some(id) = route.strip_prefix("tasks/") {
        return (200, 1, task_json(id.parse().unwrap(), 1, false));
    }
    if route == "projects/9/tasks" {
        return (500, 1, "{}".into());
    }
    let project = route.strip_prefix("projects/").map(|r| r.trim_end_matches("/tasks").parse::<i64>().unwrap());
    let open_only = query.contains("filter=");
    let page: usize = query.split('&').find_map(|q| q.strip_prefix("page=")).unwrap().parse().unwrap();
    let tasks: Vec<String> = [(11, 1, false), (12, 1, false), (13, 1, true), (21, 2, false)].into_iter()
        .filter(|(_, p, done)| project.is_none_or(|id| id == *p) && !(open_only && *done))
        .map(|(id, p, done)| task_json(id, p, done))
        .collect();
    let body = tasks.chunks(2).nth(page - 1).map(|c| c.join(",")).unwrap_or_default();
    (200, tasks.len().div_ceil(2) as u32, format!("[{body}]"))
}

/// Starts the stub; every response takes `delay`.
async fn stub(delay: Duration) -> (Arc<Mutex<VikunjaClient>>, Log) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let log = Log::default();
    let requests = log.clone();
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let requests = requests.clone();
            tokio::spawn(async move {
                let mut request = Vec::new();
                let mut buffer = [0; 1024];
                while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                    let n = socket.read(&mut buffer).await.unwrap();
                    if n == 0 { return; }
                    request.extend_from_slice(&buffer[..n]);
                }
                let path = String::from_utf8_lossy(&request).split_whitespace().nth(1).unwrap().to_string();
                requests.lock().unwrap().push(path.clone());
                tokio::time::sleep(delay).await;
                let (status, pages, body) = answer(&path);
                let response = format!("HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nx-pagination-total-pages: {pages}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
    (Arc::new(Mutex::new(VikunjaClient::new(url, "token".into()))), log)
}

fn app_with(tasks: Vec<cria::vikunja::models::Task>, project: Option<i64>) -> Arc<Mutex<App>> {
    let mut app = App::new_with_config(CriaConfig::default(), "One".into());
    app.current_project_id = project;
    app.update_all_tasks(tasks);
    Arc::new(Mutex::new(app))
}

fn task(id: i64, project: i64, done: bool) -> cria::vikunja::models::Task {
    let mut t = sample_task(id, done);
    t.project_id = project;
    t
}

async fn refreshed(app: &Arc<Mutex<App>>) {
    for _ in 0..500 {
        if !app.lock().await.refreshing { return; }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("refresh did not finish");
}

async fn details_loaded(app: &Arc<Mutex<App>>, id: i64) {
    for _ in 0..500 {
        if app.lock().await.get_detailed_task(id).is_some() { return; }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("details of {id} were not loaded");
}

fn ids(tasks: &[cria::vikunja::models::Task]) -> Vec<i64> {
    let mut ids: Vec<i64> = tasks.iter().map(|t| t.id).collect();
    ids.sort();
    ids
}

#[tokio::test]
async fn selected_project_loads_only_its_open_tasks_then_comments() {
    let (client, log) = stub(Duration::from_millis(20)).await;
    // 10 was closed or deleted elsewhere, 21 belongs to another project
    let app = app_with(vec![task(10, 1, false), task(12, 1, false), task(21, 2, false)], Some(1));
    app.lock().await.selected_task_index = 1; // task 12
    start_refresh(&mut *app.lock().await, &app, &client, true);
    refreshed(&app).await;
    details_loaded(&app, 12).await;

    let app = app.lock().await;
    assert_eq!(ids(&app.tasks), [11, 12]);
    assert_eq!(ids(&app.all_tasks), [11, 12, 21]);
    assert_eq!(app.get_selected_task().unwrap().id, 12);
    let log = log.lock().unwrap();
    assert!(log[0].starts_with("/api/v1/projects/1/tasks?") && log[0].contains("filter="), "{log:?}");
    let mut details = log[1..].to_vec();
    details.sort();
    assert_eq!(details, ["/api/v1/tasks/12", "/api/v1/tasks/12/comments"]);
}

#[tokio::test]
async fn all_projects_load_every_page() {
    let (client, log) = stub(Duration::ZERO).await;
    let app = app_with(vec![], None);
    start_refresh(&mut *app.lock().await, &app, &client, true);
    refreshed(&app).await;
    let app = app.lock().await;
    assert_eq!(ids(&app.tasks), [11, 12, 21]);
    assert_eq!(app.project_map[&2], "Two");
    assert_eq!(log.lock().unwrap().iter().filter(|p| p.starts_with("/api/v1/tasks?")).count(), 2);
}

#[tokio::test]
async fn done_tasks_load_once_a_view_shows_them() {
    let (client, _) = stub(Duration::ZERO).await;
    let app = app_with(vec![task(11, 1, false)], Some(1));
    assert!(!app.lock().await.needs_done_tasks());
    app.lock().await.cycle_task_filter();
    assert!(app.lock().await.needs_done_tasks());
    start_refresh(&mut *app.lock().await, &app, &client, true);
    refreshed(&app).await;
    let mut app = app.lock().await;
    assert!(!app.needs_done_tasks());
    assert_eq!(ids(&app.tasks), [11, 12, 13]);
    // An open-only refresh does not see what was closed since: load done tasks again
    app.apply_refreshed_tasks(Some(1), true, vec![task(11, 1, false)]);
    assert!(app.needs_done_tasks());
    assert_eq!(ids(&app.all_tasks), [11, 13]);
}

#[tokio::test]
async fn failed_refresh_keeps_the_list_and_does_not_retry() {
    let (client, _) = stub(Duration::ZERO).await;
    let app = app_with(vec![task(91, 9, false)], Some(9));
    app.lock().await.task_filter = TaskFilter::All;
    start_refresh(&mut *app.lock().await, &app, &client, true);
    refreshed(&app).await;
    let app = app.lock().await;
    assert_eq!(ids(&app.tasks), [91]);
    assert!(!app.needs_done_tasks());
}

#[tokio::test]
async fn change_during_a_refresh_fetches_again() {
    let (client, log) = stub(Duration::from_millis(100)).await;
    let app = app_with(vec![task(11, 1, false)], Some(1));
    start_refresh(&mut *app.lock().await, &app, &client, true);
    tokio::time::sleep(Duration::from_millis(40)).await;
    app.lock().await.toggle_task_completion();
    refreshed(&app).await;
    assert_eq!(log.lock().unwrap().iter().filter(|p| p.contains("/projects/1/tasks")).count(), 2);
}

#[tokio::test]
async fn scrolling_loads_details_only_where_it_stops() {
    let (client, log) = stub(Duration::ZERO).await;
    let app = app_with(vec![task(11, 1, false), task(12, 1, false)], None);
    fetch_selected_task_details(&*app.lock().await, &app, &client);
    app.lock().await.next_task();
    fetch_selected_task_details(&*app.lock().await, &app, &client);
    details_loaded(&app, 12).await;
    assert!(log.lock().unwrap().iter().all(|p| p.starts_with("/api/v1/tasks/12")));
}

#[test]
fn list_shows_ids_and_details_come_before_comments() {
    let mut config = CriaConfig::default();
    let columns: Vec<cria::config::TableColumn> = serde_yaml::from_str(
        "- {name: ID, column_type: Id, min_width: 4, max_width: 6}\n- {name: Task, column_type: Title}").unwrap();
    assert!(matches!(columns[0].column_type, TaskColumn::Id));
    config.table_columns = Some(columns.clone());
    config.column_layouts = Some(vec![cria::config::ColumnLayout { name: "default".into(), description: None, columns }]);
    let mut app = App::new_with_config(config, "One".into());
    let mut t = task(692, 1, false);
    t.comments = Some(vec![Comment { id: 1, author: None, comment: Some("a remark".into()), created: None, updated: None, reactions: None }]);
    app.update_all_tasks(vec![t]);
    app.show_info_pane = true;

    let mut terminal = Terminal::new(TestBackend::new(160, 50)).unwrap();
    terminal.draw(|f| cria::tui::ui::main::draw(f, &app)).unwrap();
    let buffer = terminal.backend().buffer();
    let rows: Vec<String> = (0..50).map(|y| (0..160).map(|x| buffer.get(x, y).symbol()).collect()).collect();
    assert!(rows.iter().any(|r| r.contains("│692  ") && r.contains("Test Task 692")), "{rows:#?}");
    let row = |text: &str| rows.iter().position(|r| r.contains(text)).unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    assert!(row("Status: ") < row("a remark") && row("ID: 692") < row("a remark"));
}

#[test]
fn switching_the_view_keeps_a_task_selected() {
    let mut app = App::new_with_config(CriaConfig::default(), "One".into());
    app.task_filter = TaskFilter::All;
    app.update_all_tasks(vec![task(1, 1, true), task(2, 1, true), task(3, 1, false)]);
    app.selected_task_index = app.tasks.iter().position(|t| t.id == 3).unwrap();
    app.cycle_task_filter(); // completed only
    assert!(app.get_selected_task().is_some());
    app.cycle_task_filter(); // active only
    assert_eq!(app.get_selected_task().unwrap().id, 3);
}

fn pick_project(app: &mut App, id: i64) {
    app.project_map = [(1, "One".to_string()), (2, "Two".to_string())].into();
    app.show_project_picker();
    app.selected_project_picker_index = app.filtered_projects.iter().position(|(p, _)| *p == id).unwrap();
    app.select_project_picker();
}

#[tokio::test]
async fn picking_a_project_reloads_it_and_drops_the_filter() {
    let (client, _) = stub(Duration::ZERO).await;
    let app = app_with(vec![task(11, 1, false)], None);
    let mut guard = app.lock().await;
    assert!(!guard.refresh_due());
    guard.current_filter_id = Some(-5);
    pick_project(&mut guard, 2);
    assert_eq!(guard.current_filter_id, None);
    assert!(guard.refresh_due());
    start_refresh(&mut guard, &app, &client, false);
    drop(guard);
    refreshed(&app).await;
    let app = app.lock().await;
    assert_eq!(ids(&app.tasks), [21]);
    assert!(!app.refresh_due());
}

#[tokio::test]
async fn picking_a_project_during_a_refresh_loads_that_project_too() {
    let (client, log) = stub(Duration::from_millis(100)).await;
    let app = app_with(vec![task(11, 1, false)], Some(1));
    start_refresh(&mut *app.lock().await, &app, &client, false);
    tokio::time::sleep(Duration::from_millis(40)).await;
    pick_project(&mut *app.lock().await, 2);
    refreshed(&app).await;
    assert_eq!(ids(&app.lock().await.tasks), [21]);
    assert!(log.lock().unwrap().iter().any(|p| p.starts_with("/api/v1/projects/2/tasks")));
}

#[test]
fn auto_refresh_follows_the_config_and_waits_for_dialogs() {
    let mut app = App::new_with_config(CriaConfig::default(), "One".into());
    app.config.refresh_interval_seconds = Some(60);
    assert!(!app.refresh_due());
    app.last_refresh = std::time::Instant::now().checked_sub(Duration::from_secs(61)).unwrap();
    assert!(app.refresh_due());
    app.show_edit_modal = true;
    assert!(!app.refresh_due());
    app.show_edit_modal = false;
    app.config.refresh_interval_seconds = Some(0);
    assert!(!app.refresh_due());
    app.config.refresh_interval_seconds = Some(60);
    app.config.auto_refresh = Some(false);
    assert!(!app.refresh_due());
}
