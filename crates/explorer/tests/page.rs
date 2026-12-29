use lexis_explorer::page;

fn scripts_closed(html: &str) -> usize {
    html.to_ascii_lowercase().matches("</script").count()
}

#[test]
fn loads_nothing_from_anywhere() {
    let html = page("{}");
    // `url(#…)` stands for something in the page itself.
    let lower = html.to_ascii_lowercase().replace("url(#", "");
    for load in [
        "http://",
        "https://",
        "src=",
        "<link ",
        "@import",
        "url(",
        "fetch(",
        "xmlhttprequest",
        "websocket",
        "import(",
    ] {
        assert!(!lower.contains(load), "the page contains {load:?}");
    }
    assert!(html.contains("default-src 'none'"));
}

#[test]
fn a_hostile_name_cannot_leave_the_data() {
    let name = "</script><img src=x onerror=alert(1)><!--</SCRIPT >";
    let json = serde_json::json!({ "name": name, "nodes": [{ "parent": -1, "name": name }] });
    let html = page(&json.to_string());

    assert_eq!(scripts_closed(&html), scripts_closed(&page("{}")));
    assert!(!html.contains("<img"));
    assert!(!html.contains("<!--"));

    // And the name still arrives whole.
    let start = html.find("id=\"data\">").unwrap() + "id=\"data\">".len();
    let data = &html[start..start + html[start..].find("</script>").unwrap()];
    let read: serde_json::Value = serde_json::from_str(data).unwrap();
    assert_eq!(read["name"], name);
}

#[test]
fn data_that_looks_like_a_template_mark_stays_data() {
    let html = page(r#"{"name":"/*SCRIPT*/ /*STYLE*/"}"#);
    assert!(html.contains(r#"{"name":"/*SCRIPT*/ /*STYLE*/"}"#));
}

#[test]
fn never_writes_markup_from_text() {
    let html = page("{}");
    for unsafe_write in [
        "innerHTML",
        "outerHTML",
        "insertAdjacentHTML",
        "document.write",
    ] {
        assert!(!html.contains(unsafe_write), "the page uses {unsafe_write}");
    }
}

#[test]
fn offers_both_ways_to_draw_the_map() {
    let html = page("{}");
    for view in ["id: 'boxes'", "id: 'honeycomb'", "function growComb"] {
        assert!(html.contains(view), "the page lacks {view}");
    }
}

#[test]
fn offers_every_view_and_colouring() {
    let html = page("{}");
    for part in ["id: 'tree'", "id: 'time'", "function drawTree", "function drawRiver", "id: 'building'", "name: 'Edits'", "name: 'Callers'", "name: 'Test advice'"] {
        assert!(html.contains(part), "the page lacks {part}");
    }
}
