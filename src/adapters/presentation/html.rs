//! Single-file HTML report: styles, scripts and the report data inlined into
//! one page.

use super::model::present;
use crate::core::analysis::Analysis;
use crate::ports::Renderer;
use serde_json::Value;

const PAGE: &str = include_str!("../../../assets/report/page.html");
const STYLE: &str = include_str!("../../../assets/report/style.css");
/// In load order: each script may use the ones before it.
const SCRIPTS: &[&str] = &[
    include_str!("../../../assets/report/toolkit.js"),
    include_str!("../../../assets/report/navigation.js"),
    include_str!("../../../assets/report/widgets.js"),
    include_str!("../../../assets/report/overview.js"),
    include_str!("../../../assets/report/boundaries.js"),
    include_str!("../../../assets/report/plot.js"),
    include_str!("../../../assets/report/map.js"),
    include_str!("../../../assets/report/modules.js"),
    include_str!("../../../assets/report/contexts.js"),
    include_str!("../../../assets/report/search.js"),
];

#[derive(Default)]
pub struct HtmlRenderer {
    /// An audit of the same collection, as `audit::json` gives it.
    pub audit: Option<Value>,
}

impl Renderer for HtmlRenderer {
    fn render(&self, a: &Analysis) -> String {
        // `</` inside JSON would end the script tag early.
        let inline = |json: serde_json::Result<String>| json.expect("report serializes").replace("</", "<\\/");
        let data = inline(serde_json::to_string(&present(a)));
        let audit = inline(serde_json::to_string(&self.audit));
        // Data goes in last so nothing inside it is mistaken for a placeholder.
        PAGE.replace("/*STYLE*/", STYLE)
            .replace("/*SCRIPT*/", &SCRIPTS.concat())
            .replace("{{TITLE}}", &escape(&a.name))
            .replace("/*LEXIS_AUDIT*/null", &audit)
            .replace("/*LEXIS_DATA*/null", &data)
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
