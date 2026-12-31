//! The explorer page: one HTML file holding its styles, its script and the data.

const PAGE: &str = include_str!("../assets/page.html");
const STYLE: &str = concat!(include_str!("../assets/style.css"), include_str!("../assets/text.css"));
/// Joined in this order into one script; each file only needs the ones before it.
const SCRIPTS: &[&str] = &[
    include_str!("../assets/model.js"),
    include_str!("../assets/layout.js"),
    include_str!("../assets/comb.js"),
    include_str!("../assets/fractal.js"),
    include_str!("../assets/lens.js"),
    include_str!("../assets/map.js"),
    include_str!("../assets/text.js"),
    include_str!("../assets/panel.js"),
    include_str!("../assets/river.js"),
    include_str!("../assets/tree.js"),
    include_str!("../assets/session.js"),
    include_str!("../assets/sketch.js"),
    include_str!("../drawings/building.js"),
    include_str!("../drawings/metro.js"),
    include_str!("../drawings/circuit.js"),
    include_str!("../drawings/orbits.js"),
    include_str!("../drawings/river.js"),
    include_str!("../drawings/strands.js"),
    include_str!("../drawings/spine.js"),
    include_str!("../drawings/foldout.js"),
    include_str!("../drawings/cases.js"),
    include_str!("../assets/gallery.js"),
    include_str!("../assets/app.js"),
];

/// Asks the program that serves the page for news. A saved page has none of it.
const LIVE: &str = include_str!("../assets/live.js");

/// The page as `lexis live` serves it: it may talk to where it came from.
pub fn live(json: &str) -> String {
    let page = page(json).replacen("default-src 'none';", "default-src 'none'; connect-src 'self';", 1);
    let (head, tail) = page.rsplit_once("</script>").expect("the page ends in its script");
    [head, LIVE, "</script>", tail].concat()
}

/// Builds the page around `json`, which is embedded as data and never as code.
///
/// Every `<` in it is written `\u003c`, which means the same inside a JSON
/// string (the only place JSON allows one) and cannot close the script element.
pub fn page(json: &str) -> String {
    let (head, rest) = split(PAGE, "/*STYLE*/");
    let (body, rest) = split(rest, "/*DATA*/");
    let (between, tail) = split(rest, "/*SCRIPT*/");
    let data = json.replace('<', "\\u003c");
    [head, STYLE, body, &data, between, &SCRIPTS.join("\n"), tail].concat()
}

fn split<'a>(text: &'a str, mark: &str) -> (&'a str, &'a str) {
    text.split_once(mark)
        .expect("the page template has every mark")
}
