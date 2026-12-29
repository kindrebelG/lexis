//! What Verilog syntax means.

use lexis_sitter::{child, lines, Meaning, Node, Walk};
use lexis_tree::Kind;
use std::cell::RefCell;
use std::collections::HashSet;

/// The system tasks that reach files.
pub const FILE_TASKS: &[&str] = &[
    "$fopen", "$fclose", "$fwrite", "$fdisplay", "$fstrobe", "$fmonitor", "$fscanf", "$fgets", "$fgetc", "$fread",
    "$readmemh", "$readmemb", "$writememh", "$writememb", "$dumpfile",
];

pub struct Script {
    /// Modules and packages this file declares, which need no import.
    here: Vec<String>,
    /// What the module around declares: its ports, signals and instances.
    held: RefCell<HashSet<String>>,
    /// What the function or block around declares, which comes first.
    inner: RefCell<Vec<String>>,
}

impl Script {
    pub fn new(here: Vec<String>) -> Self {
        Script { here, held: Default::default(), inner: Default::default() }
    }

    /// A name that only another file can have is asked for like an import.
    fn need(&self, unit: &str, name: &str, w: &mut Walk) {
        let here = if name == "*" { unit } else { name };
        if !unit.is_empty() && !self.here.iter().any(|h| h == unit) && !w.out.binds(here) {
            w.out.import(unit, &[(name, here)], 1, false);
        }
    }

    /// Say that a name is one the module around holds.
    fn via(&self, via: &str, name: &str) -> String {
        let head = via.split('.').next().filter(|h| !h.is_empty()).unwrap_or(name);
        let held = self.held.borrow().contains(head) && !self.inner.borrow().iter().any(|i| i == head);
        match (held, via) {
            (false, _) => via.to_string(),
            (true, "") => "this".to_string(),
            (true, _) => format!("this.{via}"),
        }
    }

    /// Note a use of `name`, reached through `via`, in `package` if written so.
    fn mention(&self, package: &str, path: &[&str], node: Node, w: &mut Walk) {
        let Some((name, steps)) = path.split_last() else { return };
        if !package.is_empty() {
            self.need(package, "*", w);
        }
        let via = match package {
            "" => self.via(&steps.join("."), name),
            package => std::iter::once(package).chain(steps.iter().copied()).collect::<Vec<_>>().join("."),
        };
        let kind = if steps.is_empty() { Kind::Name } else { Kind::Access };
        w.add(kind, name, &via, node, |_| {});
    }

    fn type_use(&self, package: &str, name: &str, node: Node, w: &mut Walk) {
        let via = if package.is_empty() {
            self.via("", name)
        } else {
            self.need(package, "*", w);
            package.to_string()
        };
        w.add(Kind::TypeUse, name, &via, node, |_| {});
    }
}

impl Meaning for Script {
    fn node(&self, n: Node, w: &mut Walk) {
        match n.kind() {
            "comment" | "one_line_comment" | "block_comment" | "attribute_instance" | "text_macro_definition" => {}
            "module_declaration" | "interface_declaration" | "program_declaration" => self.module(n, w),
            "package_declaration" => {
                let name = w.part(n, "name");
                let id = w.add(Kind::Space, name, "", n, |w| w.inside_but(n, &["name"]));
                w.out.publish(id);
            }
            "class_declaration" => self.class(n, w),
            "function_declaration" | "task_declaration" => self.function(n, w),
            "class_constructor_declaration" => self.body("new", n, n, w),
            "dpi_import_export" => {
                if w.text(n).starts_with("import") {
                    w.out.import("DPI-C", &[], lines(n).0, false);
                    let mut name = None;
                    find(n, "function_prototype", &mut |p| name = p.child_by_field_name("name"));
                    find(n, "task_prototype", &mut |p| name = p.child_by_field_name("name"));
                    if let Some(name) = name {
                        w.add(Kind::Function, w.text(name), "", n, |_| {});
                    }
                }
            }
            "include_compiler_directive" => {
                let file = w.text(n).split(['"', '<', '>']).nth(1).unwrap_or_default();
                if !file.is_empty() {
                    // The text is pasted in, so what it brings goes on to others.
                    w.out.import(file, &[("*", "")], lines(n).0, true);
                }
            }
            "package_import_declaration" | "package_export_declaration" => {
                let export = n.kind() == "package_export_declaration";
                each_child(n, |item| {
                    let names = simple(item, w);
                    let Some(package) = names.first() else { return };
                    match names.get(1) {
                        Some(name) => w.out.import(package, &[(name, name)], lines(item).0, export),
                        None => w.out.import(package, &[("*", "")], lines(item).0, export),
                    }
                });
            }
            "type_declaration" => self.typedef(n, w),
            "module_instantiation" | "interface_instantiation" | "program_instantiation" | "checker_instantiation" => self.instances(n, w),
            // A macro before an instance makes it look like this, wrongly.
            "udp_instantiation" if !n.has_error() => self.instances(n, w),
            "gate_instantiation" => w.inside_but(n, &["instance_name"]),
            "parameter_declaration" | "local_parameter_declaration" => self.parameters(n, w),
            "ansi_port_declaration" => self.port(n, w),
            "port_declaration" => self.old_port(n, w),
            "tf_port_item" | "tf_port_declaration" => self.argument(n, w),
            "data_declaration" | "net_declaration" => self.data(n, w),
            "always_construct" | "initial_construct" | "final_construct" => {
                self.scoped(n, w, |w| {
                    w.add(Kind::Closure, "", "", n, |w| w.inside(n));
                });
            }
            "conditional_statement" | "if_generate_construct" => step(Kind::Branch, n, w),
            "case_statement" | "case_generate_construct" => step(Kind::Match, n, w),
            "loop_statement" | "loop_generate_construct" => step(Kind::Loop, n, w),
            "wait_statement" => step(Kind::Wait, n, w),
            "jump_statement" if w.text(n).starts_with("return") => step(Kind::Return, n, w),
            "blocking_assignment" | "nonblocking_assignment" | "net_assignment" => {
                let mut left = None;
                for kind in ["variable_lvalue", "net_lvalue"] {
                    find(n, kind, &mut |l| left = left.or(Some(l)));
                }
                let mut path = vec![];
                if let Some(left) = left {
                    let mut names = None;
                    find(left, "hierarchical_identifier", &mut |h| names = names.or(Some(h)));
                    path = simple(names.unwrap_or(left), w);
                }
                let (name, via) = path.split_last().map(|(n, v)| (*n, self.via(&v.join("."), n))).unwrap_or_default();
                w.add(Kind::Change, name, &via, n, |w| w.inside(n));
            }
            "net_lvalue" => {
                if let Some(name) = child(n, "simple_identifier") {
                    self.mention("", &[w.text(name)], name, w);
                }
                w.inside(n);
            }
            "hierarchical_identifier" => {
                let path = simple(n, w);
                self.mention("", &path, n, w);
                w.inside_but_identifiers(n);
            }
            "primary" | "constant_primary" => {
                let package = child(n, "package_scope").map_or("", |p| scope(p, w));
                each_child(n, |c| match c.kind() {
                    "package_scope" => {}
                    "simple_identifier" => self.mention(package, &[w.text(c)], c, w),
                    "hierarchical_identifier" => self.mention(package, &simple(c, w), c, w),
                    _ => w.visit(c),
                });
            }
            "tf_call" => self.call(n, w),
            "method_call" => self.method_call(n, w),
            "system_tf_call" => {
                let name = child(n, "system_tf_identifier").map_or("", |c| w.text(c));
                if FILE_TASKS.contains(&name) {
                    w.add(Kind::Call, name, "", n, |w| w.inside(n));
                } else {
                    w.inside(n);
                }
            }
            "class_type" => {
                let names = simple(n, w);
                if let Some((name, package)) = names.split_last() {
                    self.type_use(&package.join("."), name, n, w);
                }
                w.inside_but_identifiers(n);
            }
            "data_type" => {
                let package = child(n, "class_scope").map_or("", |p| scope(p, w));
                each_child(n, |c| match c.kind() {
                    "class_scope" => {}
                    "simple_identifier" => {
                        // An interface held by a class is one of the files' own.
                        if w.text(n).starts_with("virtual") {
                            self.need(w.text(c), w.text(c), w);
                        }
                        self.type_use(package, w.text(c), c, w);
                    }
                    _ => w.visit(c),
                });
            }
            "casting_type" => match child(n, "simple_identifier") {
                Some(name) => self.type_use("", w.text(name), name, w),
                None => w.inside(n),
            },
            "interface_port_header" => {
                if let Some(name) = n.child_by_field_name("interface_name") {
                    self.need(w.text(name), w.text(name), w);
                    self.type_use("", w.text(name), name, w);
                }
            }
            "expression" | "constant_expression" => match (n.child_by_field_name("left"), n.child_by_field_name("right")) {
                (Some(left), Some(right)) => {
                    let sign = w.source.get(left.end_byte()..right.start_byte()).unwrap_or_default().trim();
                    w.add_weighing(n, sign);
                }
                _ if n.child_by_field_name("operator").is_some_and(|o| w.text(o) == "!") => w.add_weighing(n, "!"),
                _ => w.inside(n),
            },
            "integral_number" | "real_number" | "unbased_unsized_literal" | "string_literal" => w.add_value(n),
            _ => w.inside(n),
        }
    }
}

impl Script {
    fn module(&self, n: Node, w: &mut Walk) {
        let mut name = n.child_by_field_name("name");
        for header in ["module_ansi_header", "module_nonansi_header", "interface_ansi_header", "interface_nonansi_header", "program_ansi_header", "program_nonansi_header"] {
            name = name.or_else(|| child(n, header)?.child_by_field_name("name"));
        }
        let Some(name) = name else { return w.inside(n) };
        let mut held = HashSet::new();
        declared_in(n, w, &mut held);
        let around = self.held.replace(held);
        let id = w.add(Kind::Type, w.text(name), "", n, |w| {
            each_child(n, |c| {
                if c.kind().ends_with("_header") {
                    w.inside_but(c, &["name"]);
                } else if c != name {
                    w.visit(c);
                }
            });
        });
        w.out.publish(id);
        self.held.replace(around);
    }

    /// Run `fill` with what `n` declares for itself set in front.
    fn scoped(&self, n: Node, w: &mut Walk, fill: impl FnOnce(&mut Walk)) {
        let mut names = HashSet::new();
        each_child(n, |c| declared_in(c, w, &mut names));
        let before = self.inner.borrow().len();
        self.inner.borrow_mut().extend(names);
        fill(w);
        self.inner.borrow_mut().truncate(before);
    }

    fn class(&self, n: Node, w: &mut Walk) {
        let Some(name) = n.child_by_field_name("name") else { return w.inside(n) };
        let kind = if w.text(n).starts_with("interface") { Kind::Contract } else { Kind::Type };
        let id = w.add(kind, w.text(name), "", n, |w| {
            each_child(n, |c| match c.kind() {
                "class_type" => {
                    let names = simple(c, w);
                    if let Some((parent, package)) = names.split_last() {
                        w.add(Kind::Parent, parent, &package.join("."), c, |_| {});
                    }
                    w.inside_but_identifiers(c);
                }
                _ if c != name => w.visit(c),
                _ => {}
            });
        });
        w.out.publish(id);
    }

    fn function(&self, n: Node, w: &mut Walk) {
        let body = child(n, "function_body_declaration").or_else(|| child(n, "task_body_declaration"));
        let Some(body) = body else { return w.inside(n) };
        let Some(name) = body.child_by_field_name("name") else { return w.inside(n) };
        match child(body, "class_scope") {
            // `function void c::f()`: more of a class declared elsewhere.
            Some(of) => {
                w.add(Kind::Extension, scope(of, w), "", n, |w| self.body(w.text(name), n, body, w));
            }
            None => self.body(w.text(name), n, body, w),
        }
    }

    fn body(&self, name: &str, whole: Node, body: Node, w: &mut Walk) {
        // Those of a module can only be reached through an instance of it.
        let open = !w.out.is_within(|k| k == Kind::Type) || w.out.current() == Kind::Extension;
        let id = w.add(Kind::Function, name, "", whole, |w| {
            let mut takes = vec![];
            find(body, "tf_port_item", &mut |p| takes.push(written(p, w)));
            find(body, "tf_port_declaration", &mut |p| takes.push(written(p, w)));
            let gives = child(body, "data_type_or_void").map_or("", |t| w.text(t));
            w.out.promise(&takes, gives);
            self.scoped(body, w, |w| {
                each_child(body, |c| {
                    if body.child_by_field_name("name") != Some(c) && c.kind() != "class_scope" {
                        w.visit(c);
                    }
                });
            });
        });
        if open {
            w.out.publish(id);
        }
    }

    fn typedef(&self, n: Node, w: &mut Walk) {
        let Some(name) = n.child_by_field_name("type_name") else { return w.inside(n) };
        let data = child(n, "data_type");
        let part = |kind| data.and_then(|d| child(d, kind));
        let kind = if part("struct_union").is_some() {
            Kind::Type
        } else if part("enum_name_declaration").is_some() {
            Kind::Choice
        } else {
            Kind::Alias
        };
        let open = !w.out.is_within(|k| matches!(k, Kind::Type | Kind::Function | Kind::Closure));
        let id = w.add(kind, w.text(name), "", n, |w| {
            let Some(data) = data else { return w.inside_but(n, &["type_name"]) };
            each_child(data, |c| match c.kind() {
                "enum_name_declaration" => {
                    if let Some(variant) = child(c, "simple_identifier") {
                        let id = w.add(Kind::Variant, w.text(variant), "", c, |w| {
                            each_child(c, |v| {
                                if v != variant {
                                    w.visit(v);
                                }
                            });
                        });
                        if open {
                            w.out.publish(id);
                        }
                    }
                }
                "struct_union_member" => {
                    let of = child(c, "data_type_or_void");
                    let mut fields = vec![];
                    find(c, "variable_decl_assignment", &mut |f| fields.extend(f.child_by_field_name("name")));
                    for (i, field) in fields.iter().enumerate() {
                        let id = w.add(Kind::Field, w.text(*field), "", c, |w| {
                            w.out.promise(&[], of.map_or("", |t| w.text(t)));
                            if i == 0 && let Some(of) = of {
                                w.visit(of);
                            }
                        });
                        if open {
                            w.out.publish(id);
                        }
                    }
                }
                // The type it is another name for.
                "simple_identifier" => self.type_use(part("class_scope").map_or("", |p| scope(p, w)), w.text(c), c, w),
                "class_scope" => {}
                _ => w.visit(c),
            });
        });
        if open {
            w.out.publish(id);
        }
    }

    fn instances(&self, n: Node, w: &mut Walk) {
        let Some(of) = n.child_by_field_name("instance_type") else { return w.inside(n) };
        if of.kind() == "package_scope" {
            return w.inside(n);
        }
        let of = w.text(of);
        self.need(of, of, w);
        // Several instances may be written after one name.
        let mut each = vec![];
        each_child(n, |c| {
            if matches!(c.kind(), "hierarchical_instance" | "udp_instance" | "name_of_instance") {
                each.push(c);
            }
        });
        if n.kind() == "checker_instantiation" || each.is_empty() {
            each = vec![n];
        }
        for (i, one) in each.iter().enumerate() {
            let mut name = None;
            find(*one, "name_of_instance", &mut |x| name = name.or(x.child_by_field_name("instance_name")));
            let make = |w: &mut Walk| {
                w.add(Kind::Make, of, "", n, |w| {
                    each_child(n, |c| match c.kind() {
                        "parameter_value_assignment" if i == 0 => w.visit(c),
                        "list_of_checker_port_connections" => w.inside(c),
                        _ => {}
                    });
                    if *one != n {
                        each_child(*one, |c| {
                            if c.kind() != "name_of_instance" {
                                w.visit(c);
                            }
                        });
                    }
                });
            };
            match name {
                Some(name) if !w.out.is_within(|k| matches!(k, Kind::Function | Kind::Closure)) => {
                    w.add(Kind::Field, w.text(name), "", n, make);
                }
                _ => make(w),
            }
        }
    }

    /// What can be set from outside is a parameter; the rest is a constant.
    fn parameters(&self, n: Node, w: &mut Walk) {
        let local = w.text(n).starts_with("localparam");
        let kind = if w.out.is_within(|k| matches!(k, Kind::Function | Kind::Closure)) {
            Kind::Local
        } else if !local && w.out.current() == Kind::Type {
            Kind::Param
        } else {
            Kind::Constant
        };
        let of = child(n, "data_type_or_implicit");
        if let Some(of) = of {
            w.visit(of);
        }
        let mut all = vec![];
        for part in ["param_assignment", "type_assignment"] {
            find(n, part, &mut |a| all.push(a));
        }
        let open = kind == Kind::Param || kind == Kind::Constant && !local && !w.out.is_within(|k| k == Kind::Type);
        for one in all {
            let Some(name) = one.child_by_field_name("name").or_else(|| child(one, "simple_identifier")) else { continue };
            let id = w.add(kind, w.text(name), "", one, |w| {
                each_child(one, |c| {
                    if c != name {
                        w.visit(c);
                    }
                });
            });
            if open {
                w.out.publish(id);
            }
        }
    }

    fn port(&self, n: Node, w: &mut Walk) {
        let Some(name) = n.child_by_field_name("port_name") else { return w.inside(n) };
        let id = w.add(Kind::Param, w.text(name), "", n, |w| {
            let header = w.source.get(n.start_byte()..name.start_byte()).unwrap_or_default().trim();
            w.out.promise(&[], header);
            each_child(n, |c| {
                if c != name {
                    w.visit(c);
                }
            });
        });
        w.out.publish(id);
    }

    /// `input [7:0] a, b;` below the header of a module.
    fn old_port(&self, n: Node, w: &mut Walk) {
        let mut names = vec![];
        for list in ["list_of_port_identifiers", "list_of_variable_identifiers", "list_of_variable_port_identifiers", "list_of_interface_identifiers"] {
            find(n, list, &mut |l| each_child(l, |c| {
                if c.kind() == "simple_identifier" {
                    names.push(c);
                }
            }));
        }
        let Some(first) = names.first() else { return w.inside(n) };
        let header = w.source.get(n.start_byte()..first.start_byte()).unwrap_or_default().trim();
        for (i, name) in names.iter().enumerate() {
            let id = w.add(Kind::Param, w.text(*name), "", n, |w| {
                w.out.promise(&[], header);
                if i == 0 {
                    each_child(n, |d| each_child(d, |c| {
                        if !c.kind().starts_with("list_of") {
                            w.visit(c);
                        }
                    }));
                }
            });
            w.out.publish(id);
        }
    }

    /// What a function or task takes.
    fn argument(&self, n: Node, w: &mut Walk) {
        let mut names: Vec<Node> = n.child_by_field_name("name").into_iter().collect();
        find(n, "list_of_tf_variable_identifiers", &mut |l| each_child(l, |c| {
            if c.kind() == "simple_identifier" {
                names.push(c);
            }
        }));
        for name in names {
            w.add(Kind::Param, w.text(name), "", n, |w| {
                each_child(n, |c| {
                    if c != name && c.kind() != "list_of_tf_variable_identifiers" {
                        w.visit(c);
                    }
                });
            });
        }
    }

    /// Signals and variables.
    fn data(&self, n: Node, w: &mut Walk) {
        let mut all = vec![];
        for part in ["list_of_variable_decl_assignments", "list_of_net_decl_assignments"] {
            if let Some(list) = child(n, part) {
                each_child(list, |c| all.push(c));
            }
        }
        if all.is_empty() {
            return w.inside(n);
        }
        let kind = if w.out.is_within(|k| matches!(k, Kind::Function | Kind::Closure)) {
            Kind::Local
        } else if w.out.current() == Kind::Type {
            Kind::Field
        } else {
            // A package holds no signals worth a node: only its type counts.
            return w.inside(n);
        };
        // `bus_t x;` in a net declaration names its type directly.
        let named = (n.kind() == "net_declaration").then(|| child(n, "simple_identifier")).flatten();
        let mut typed = false;
        for one in all {
            let Some(name) = one.child_by_field_name("name").or_else(|| child(one, "simple_identifier")) else { continue };
            w.add(kind, w.text(name), "", one, |w| {
                // The type is noted once for each, so members are found.
                if let Some(t) = named {
                    self.type_use("", w.text(t), t, w);
                } else if let Some(of) = child(n, "data_type_or_implicit") {
                    if !typed || child(of, "data_type").is_some_and(|d| child(d, "simple_identifier").or(child(d, "class_type")).is_some()) {
                        w.visit(of);
                    }
                }
                typed = true;
                each_child(one, |c| {
                    if c != name {
                        w.visit(c);
                    }
                });
            });
        }
    }

    fn call(&self, n: Node, w: &mut Walk) {
        let package = child(n, "package_scope").map_or("", |p| scope(p, w));
        let names = child(n, "hierarchical_identifier").map_or_else(|| simple(n, w), |h| simple(h, w));
        let Some((name, steps)) = names.split_last() else { return w.inside(n) };
        let arguments = child(n, "list_of_arguments");
        // Without brackets the grammar cannot tell a call from a name read;
        // only as a statement of its own is it surely a call.
        if !stands(n) && !w.text(n).contains('(') {
            return self.mention(package, &names, n, w);
        }
        if !package.is_empty() {
            self.need(package, "*", w);
        }
        let via = match package {
            "" => self.via(&steps.join("."), name),
            package => package.to_string(),
        };
        w.add(Kind::Call, name, &via, n, |w| {
            if let Some(a) = arguments {
                w.inside(a);
            }
        });
    }

    /// `pkg::f(x)` and `made().f(x)`.
    fn method_call(&self, n: Node, w: &mut Walk) {
        let Some(body) = child(n, "method_call_body") else { return w.inside(n) };
        let Some(name) = body.child_by_field_name("name") else { return w.inside(n) };
        let Some(object) = n.named_child(0).filter(|o| *o != body) else { return w.inside(n) };
        let written = w.text(object);
        let plain = written.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | ':'));
        let through = w.source.get(object.end_byte()..body.start_byte()).unwrap_or_default();
        // `{a.b}` comes out as a call too: without brackets it is a read.
        if !stands(n) && !w.text(n).contains('(') {
            if plain && !through.contains("::") {
                let mut path: Vec<&str> = written.split('.').collect();
                path.push(w.text(name));
                return self.mention("", &path, n, w);
            }
            if !plain {
                let id = w.add(Kind::Access, w.text(name), "", n, |w| w.visit(object));
                w.out.reached(id);
                return;
            }
        }
        let via = match () {
            _ if !plain => String::new(),
            _ if through.contains("::") => {
                self.need(written, "*", w);
                written.to_string()
            }
            _ => self.via(written, name.utf8_text(w.source.as_bytes()).unwrap_or_default()),
        };
        let id = w.add(Kind::Call, w.text(name), &via, n, |w| {
            if !plain {
                w.visit(object);
            }
            w.inside_but(body, &["name"]);
        });
        if !plain {
            w.out.reached(id);
        }
    }
}

trait Rest {
    fn inside_but_identifiers(&mut self, n: Node);
}

impl Rest for Walk<'_> {
    fn inside_but_identifiers(&mut self, n: Node) {
        each_child(n, |c| {
            if c.kind() != "simple_identifier" {
                self.visit(c);
            }
        });
    }
}

/// Written as a statement of its own, which only a call can be.
fn stands(n: Node) -> bool {
    n.parent().and_then(|p| p.parent()).is_some_and(|p| p.kind() == "subroutine_call_statement")
}

fn step(kind: Kind, n: Node, w: &mut Walk) {
    w.add(kind, "", "", n, |w| w.inside(n));
}

fn each_child<'t>(n: Node<'t>, mut to: impl FnMut(Node<'t>)) {
    let mut cursor = n.walk();
    for c in n.named_children(&mut cursor) {
        to(c);
    }
}

/// Every outermost node of a kind inside `n`.
fn find<'t>(n: Node<'t>, kind: &str, to: &mut dyn FnMut(Node<'t>)) {
    let mut left = vec![n];
    while let Some(at) = left.pop() {
        if at.kind() == kind {
            to(at);
            continue;
        }
        let from = left.len();
        each_child(at, |c| left.push(c));
        left[from..].reverse();
    }
}

fn simple<'a>(n: Node, w: &Walk<'a>) -> Vec<&'a str> {
    let mut out = vec![];
    each_child(n, |c| {
        if c.kind() == "simple_identifier" {
            out.push(w.text(c));
        }
    });
    out
}

/// `pkg` of `pkg::`.
fn scope<'a>(n: Node, w: &Walk<'a>) -> &'a str {
    w.text(n).trim().trim_end_matches("::").trim()
}

/// The type of an argument, as written.
fn written(n: Node, w: &Walk) -> String {
    let of = ["tf_port_direction", "data_type_or_implicit"].iter().filter_map(|k| child(n, k)).map(|c| w.text(c));
    of.collect::<Vec<_>>().join(" ")
}

/// The names a module, function or block declares for its own use.
fn declared_in(n: Node, w: &Walk, out: &mut HashSet<String>) {
    let mut left = vec![n];
    while let Some(at) = left.pop() {
        let name = match at.kind() {
            // Their names are the module's, what is inside them is not.
            "function_declaration" | "task_declaration" if at != n => {
                let body = child(at, "function_body_declaration").or_else(|| child(at, "task_body_declaration"));
                out.extend(body.and_then(|b| b.child_by_field_name("name")).map(|name| w.text(name).to_string()));
                continue;
            }
            "class_declaration" | "data_type" if at != n => continue,
            "type_declaration" => {
                out.extend(at.child_by_field_name("type_name").map(|name| w.text(name).to_string()));
                continue;
            }
            "ansi_port_declaration" => at.child_by_field_name("port_name"),
            "variable_decl_assignment" => at.child_by_field_name("name"),
            "net_decl_assignment" | "param_assignment" => child(at, "simple_identifier"),
            "name_of_instance" => at.child_by_field_name("instance_name"),
            "tf_port_item" => at.child_by_field_name("name"),
            "list_of_port_identifiers" | "list_of_variable_identifiers" | "list_of_tf_variable_identifiers" => {
                each_child(at, |c| {
                    if c.kind() == "simple_identifier" {
                        out.insert(w.text(c).to_string());
                    }
                });
                None
            }
            _ => None,
        };
        if let Some(name) = name {
            out.insert(w.text(name).to_string());
        }
        each_child(at, |c| left.push(c));
    }
}
