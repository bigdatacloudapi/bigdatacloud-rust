/// Query string entries. Empty values are never inserted.
#[derive(Debug, Clone, Default)]
pub(crate) struct Query {
    pairs: Vec<(String, String)>,
}

impl Query {
    pub(crate) fn new() -> Self {
        Self { pairs: Vec::new() }
    }

    pub(crate) fn push(&mut self, name: &str, value: impl AsRef<str>) {
        let value = value.as_ref();
        if name.is_empty() || value.is_empty() {
            return;
        }
        self.pairs.push((name.to_string(), value.to_string()));
    }

    pub(crate) fn text(&mut self, name: &str, value: Option<&str>) {
        if let Some(value) = value {
            if !value.trim().is_empty() {
                self.push(name, value);
            }
        }
    }

    pub(crate) fn text_or_omit(&mut self, name: &str, value: &str) {
        self.text(name, Some(value));
    }

    pub(crate) fn flag(&mut self, name: &str, value: Option<bool>) {
        if let Some(value) = value {
            self.push(name, if value { "true" } else { "false" });
        }
    }

    pub(crate) fn number(&mut self, name: &str, value: impl ToString) {
        self.push(name, value.to_string());
    }

    pub(crate) fn pairs(&self) -> &[(String, String)] {
        &self.pairs
    }
}
