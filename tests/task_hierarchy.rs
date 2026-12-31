use cria::config::CriaConfig;
use cria::tui::app::state::App;
use cria::vikunja::models::Task;
use std::collections::HashMap;

fn related(id: i64, done: bool) -> Task {
    Task { id, done, ..Default::default() }
}

fn task(id: i64, parent: Option<Task>, subtasks: &[i64]) -> Task {
    let mut relations = HashMap::new();
    if let Some(parent) = parent {
        relations.insert("parenttask".to_string(), vec![parent]);
    }
    if !subtasks.is_empty() {
        relations.insert("subtask".to_string(), subtasks.iter().map(|&id| related(id, false)).collect());
    }
    Task { id, index: Some(id), project_id: 1, related_tasks: Some(relations), ..Default::default() }
}

/// Ids and the column where the title starts, in list order
fn listed(tasks: Vec<Task>) -> Vec<(i64, usize)> {
    let mut app = App::new_with_config(CriaConfig::default(), "Inbox".to_string());
    app.apply_filter_tasks(tasks);
    app.tasks.iter().map(|t| {
        let (indent, prefix) = app.get_task_hierarchy_info(t);
        (t.id, indent + prefix.chars().count())
    }).collect()
}

#[test]
fn all_levels_are_listed_below_their_parent() {
    let tasks = vec![
        task(1, None, &[4, 2]),
        task(2, Some(related(1, false)), &[5, 3]),
        task(3, Some(related(2, false)), &[6]),
        task(4, Some(related(1, false)), &[]),
        task(5, Some(related(2, false)), &[]),
        task(6, Some(related(3, false)), &[]),
        task(7, None, &[]),
    ];
    assert_eq!(listed(tasks), [(1, 0), (2, 2), (3, 3), (6, 4), (5, 3), (4, 2), (7, 0)]);
}

#[test]
fn parent_with_a_higher_index_comes_first() {
    let tasks = vec![
        task(1, Some(related(2, false)), &[]),
        task(2, Some(related(3, false)), &[1]),
        task(3, None, &[2]),
    ];
    assert_eq!(listed(tasks), [(3, 0), (2, 2), (1, 3)]);
}

#[test]
fn subtasks_of_unlisted_parents_are_kept() {
    let tasks = vec![
        task(1, Some(related(98, false)), &[2]),
        task(2, Some(related(1, false)), &[]),
        task(3, Some(related(99, true)), &[]),
    ];
    assert_eq!(listed(tasks), [(1, 2), (2, 3), (3, 0)]);
}

#[test]
fn relation_cycles_lose_no_task() {
    let tasks = vec![
        task(1, Some(related(2, false)), &[2]),
        task(2, Some(related(1, false)), &[1]),
    ];
    let ids: Vec<i64> = listed(tasks).iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, [1, 2]);
}
