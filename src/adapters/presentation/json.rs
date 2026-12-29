//! JSON output of the full report.

use super::model::present;
use crate::core::analysis::Analysis;
use crate::ports::Renderer;

pub struct JsonRenderer {
    pub pretty: bool,
}

impl Renderer for JsonRenderer {
    fn render(&self, a: &Analysis) -> String {
        let report = present(a);
        if self.pretty { serde_json::to_string_pretty(&report) } else { serde_json::to_string(&report) }.expect("report serializes")
    }
}
