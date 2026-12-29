//! What is brought in and handed on.

use super::*;

pub(super) fn unquote(s: &str) -> &str {
    s.trim_matches(['"', '\'', '`'])
}

impl<'s> Reader<'s> {
    fn module(&self, of: &StringLiteral) -> &'s str {
        unquote(self.text(of.span))
    }

    pub(super) fn import<'a>(&mut self, it: &ImportDeclaration<'a>) {
        let names: Vec<(&str, &str)> = it.specifiers.iter().flatten().map(|s| match s {
            ImportDeclarationSpecifier::ImportSpecifier(s) => (self.text(s.imported.span()), self.text(s.local.span)),
            ImportDeclarationSpecifier::ImportDefaultSpecifier(s) => ("default", self.text(s.local.span)),
            ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => ("*", self.text(s.local.span)),
        }).collect();
        let (module, line) = (self.module(&it.source), self.line(it.span.start));
        self.out.import(module, &names, line, false);
    }

    /// `import x = require("y")` is `import * as x`; `import A = B.C` only
    /// gives something here another name.
    pub(super) fn import_equals<'a>(&mut self, it: &TSImportEqualsDeclaration<'a>) {
        match &it.module_reference {
            TSModuleReference::ExternalModuleReference(r) => {
                let (module, here, line) = (self.module(&r.expression), self.text(it.id.span), self.line(it.span.start));
                self.out.import(module, &[("*", here)], line, false);
            }
            TSModuleReference::IdentifierReference(id) => {
                self.visit_binding_identifier(&it.id);
                self.visit_identifier_reference(id);
            }
            TSModuleReference::QualifiedName(q) => {
                self.visit_binding_identifier(&it.id);
                walk::walk_ts_qualified_name(self, q);
            }
        }
    }

    /// `import("./x")` and `require("./x")` bring in all of a module, under the
    /// names the declaration around them takes.
    pub(super) fn bring_all(&mut self, module: &str, call: Span) {
        let here = if self.bound.0 == call { self.bound.1 } else { "" };
        let names: Vec<(&str, &str)> = match here.strip_prefix('{') {
            Some(list) => list.trim_end_matches('}').split(',').filter_map(|one| {
                let (name, here) = one.split_once(':').unwrap_or((one, one));
                (!name.trim().is_empty()).then_some((name.trim(), here.trim()))
            }).collect(),
            None => vec![("*", here)],
        };
        let line = self.line(call.start);
        self.out.import(module, &names, line, false);
    }

    pub(super) fn dynamic_import<'a>(&mut self, it: &ImportExpression<'a>) {
        if let Expression::StringLiteral(module) = &it.source {
            let module = self.module(module);
            return self.bring_all(module, it.span);
        }
        self.add(Kind::Call, "", "", it.span, |r| walk::walk_import_expression(r, it));
    }

    pub(super) fn import_type<'a>(&mut self, it: &TSImportType<'a>) {
        let module = self.module(&it.source);
        self.bring_all(module, it.span);
        if let Some(arguments) = &it.type_arguments {
            self.visit_ts_type_parameter_instantiation(arguments);
        }
    }

    pub(super) fn export_all<'a>(&mut self, it: &ExportAllDeclaration<'a>) {
        let here = it.exported.as_ref().map_or("", |e| self.text(e.span()));
        let (module, line) = (self.module(&it.source), self.line(it.span.start));
        self.out.import(module, &[("*", here)], line, true);
    }

    fn listed<'a>(&self, specifiers: &[ExportSpecifier<'a>]) -> Vec<(&'s str, &'s str)> {
        specifiers.iter().map(|s| (self.text(s.local.span()), self.text(s.exported.span()))).collect()
    }

    pub(super) fn export_from<'a>(&mut self, it: &ExportFromDeclaration<'a>) {
        let listed = self.listed(&it.specifiers);
        let names = if listed.is_empty() { vec![("*", "")] } else { listed };
        let (module, line) = (self.module(&it.source), self.line(it.span.start));
        self.out.import(module, &names, line, true);
    }

    /// Handing on what is already here: `export { save as store }`.
    pub(super) fn export_list<'a>(&mut self, it: &ExportNamedDeclaration<'a>) {
        let listed = self.listed(&it.specifiers);
        if !listed.is_empty() {
            let line = self.line(it.span.start);
            self.out.import("", &listed, line, true);
        }
    }

    pub(super) fn export(&mut self, main: bool, fill: impl FnOnce(&mut Self)) {
        let first = self.out.next();
        fill(self);
        self.out.publish_from(first);
        if main {
            self.out.main_from(first);
        }
    }
}
