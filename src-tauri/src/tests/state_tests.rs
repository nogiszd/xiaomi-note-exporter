use std::path::PathBuf;

use crate::state::ActiveExportState;

fn active_export() -> ActiveExportState {
    ActiveExportState {
        session_id: "session".to_string(),
        split: true,
        name_by_title: false,
        chrono_timestamp_format: String::new(),
        chrono_created_date_format: String::new(),
        export_images: false,
        output_root: PathBuf::new(),
        images_dir: PathBuf::new(),
        total_notes: 100,
        notes_count: 0,
        images_count: 0,
        started_at: None,
        auth_window_label: String::new(),
        recent_keys: Default::default(),
        list_scroll_top: 0.0,
    }
}

#[test]
fn resume_point_keeps_only_the_latest_keys_in_order() {
    let mut export = active_export();
    for index in 1..=25 {
        export.notes_count += 1;
        export.remember_list_position(Some(format!("id:{index}")), f64::from(index) * 10.0);
    }

    let point = export.resume_point();

    assert_eq!(point.notes_count, 25);
    assert_eq!(point.total_notes, 100);
    assert_eq!(point.scroll_top, 250.0);
    assert_eq!(point.exported_keys.len(), 20);
    assert_eq!(point.exported_keys.first().unwrap(), "id:6");
    assert_eq!(point.exported_keys.last().unwrap(), "id:25");
}

#[test]
fn resume_point_keeps_the_last_key_when_a_note_has_none() {
    let mut export = active_export();
    export.remember_list_position(Some("id:1".to_string()), 10.0);
    export.remember_list_position(None, 20.0);

    let point = export.resume_point();

    assert_eq!(point.exported_keys, vec!["id:1"]);
    assert_eq!(point.scroll_top, 20.0);
}
