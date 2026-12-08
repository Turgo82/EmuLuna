use eframe::egui;
use std::{
    collections::HashMap,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Default)]
pub struct SessionLog {
    history: Vec<Notice>,
    seen: HashMap<&'static str, String>,
}

struct Notice {
    source: &'static str,
    active: bool,
    message: String,
    time: String,
}

impl SessionLog {
    pub fn update(&mut self, source: &'static str, message: &str, active: bool) {
        let message = message.trim();
        let previous = self.seen.entry(source).or_default();
        let changed = previous != message;
        if changed {
            *previous = message.into();
        }
        let existing = self
            .history
            .iter_mut()
            .find(|notice| notice.source == source && notice.active);
        if let Some(notice) = existing {
            if !message.is_empty() && changed {
                notice.message = message.chars().take(2000).collect();
                notice.time = timestamp();
            }
            notice.active = active;
            return;
        }
        if message.is_empty() || !changed {
            return;
        }
        if !active
            && self
                .history
                .first()
                .is_some_and(|notice| notice.message == message)
        {
            return;
        }
        self.history.insert(
            0,
            Notice {
                source,
                active,
                message: message.chars().take(2000).collect(),
                time: timestamp(),
            },
        );
        if self.history.len() > 100 {
            if let Some(index) = self.history.iter().rposition(|notice| !notice.active) {
                self.history.remove(index);
            }
        }
    }

    pub fn show(&self, ui: &mut egui::Ui) {
        if self.history.is_empty() {
            ui.weak("No activity recorded yet.");
        }
        for notice in &self.history {
            ui.weak(&notice.time);
            ui.add(egui::Label::new(&notice.message).wrap().selectable(true));
            ui.separator();
        }
    }
}

fn timestamp() -> String {
    let minutes = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 60;
    format!("{:02}:{:02} UTC", minutes / 60 % 24, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_reuses_a_row_and_repeated_messages_are_ignored() {
        let mut log = SessionLog::default();
        log.update("import", "Importing game 1", true);
        log.update("import", "Importing game 2", true);
        assert_eq!(log.history.len(), 1);
        log.update("import", "Imported 2 games", false);
        log.update("import", "Imported 2 games", false);
        assert_eq!(log.history.len(), 1);
        assert_eq!(log.history[0].message, "Imported 2 games");
        assert!(!log.history[0].active);
    }

    #[test]
    fn retains_latest_messages_with_a_bounded_history() {
        let mut log = SessionLog::default();
        for index in 0..110 {
            log.update("session", &format!("Notice {index}"), false);
        }
        assert_eq!(log.history.len(), 100);
        assert_eq!(log.history[0].message, "Notice 109");
    }
}
