//! Registro de mensajes de la sesión: avisos, errores y bitácora de acciones.

use chrono::{DateTime, Local};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MessageLevel {
    Info,
    Success,
    Warning,
    Error,
}

impl MessageLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "Información",
            Self::Success => "Correcto",
            Self::Warning => "Advertencia",
            Self::Error => "Error",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Message {
    pub at: DateTime<Local>,
    pub level: MessageLevel,
    pub text: String,
}

/// Bitácora de la sesión. Se conserva un máximo de mensajes para no crecer sin límite.
#[derive(Clone, Debug, Default)]
pub struct MessageLog {
    items: Vec<Message>,
    unread: usize,
}

impl MessageLog {
    pub const MAX: usize = 2000;

    pub fn push(&mut self, level: MessageLevel, text: impl Into<String>) {
        let text = text.into();
        match level {
            MessageLevel::Error => tracing::error!("{text}"),
            MessageLevel::Warning => tracing::warn!("{text}"),
            _ => tracing::info!("{text}"),
        }
        self.items.push(Message { at: Local::now(), level, text });
        self.unread += 1;
        if self.items.len() > Self::MAX {
            let excess = self.items.len() - Self::MAX;
            self.items.drain(..excess);
        }
    }

    pub fn info(&mut self, t: impl Into<String>) {
        self.push(MessageLevel::Info, t)
    }
    pub fn success(&mut self, t: impl Into<String>) {
        self.push(MessageLevel::Success, t)
    }
    pub fn warn(&mut self, t: impl Into<String>) {
        self.push(MessageLevel::Warning, t)
    }
    pub fn error(&mut self, t: impl Into<String>) {
        self.push(MessageLevel::Error, t)
    }

    pub fn items(&self) -> &[Message] {
        &self.items
    }
    pub fn last(&self) -> Option<&Message> {
        self.items.last()
    }
    pub fn unread(&self) -> usize {
        self.unread
    }
    pub fn mark_read(&mut self) {
        self.unread = 0;
    }
    pub fn clear(&mut self) {
        self.items.clear();
        self.unread = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_is_bounded_and_tracks_unread() {
        let mut l = MessageLog::default();
        for i in 0..(MessageLog::MAX + 10) {
            l.info(format!("m{i}"));
        }
        assert_eq!(l.items().len(), MessageLog::MAX);
        assert_eq!(l.last().unwrap().text, format!("m{}", MessageLog::MAX + 9));
        assert!(l.unread() > 0);
        l.mark_read();
        assert_eq!(l.unread(), 0);
    }
}
