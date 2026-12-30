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

    /// `import("./x")` and `require("./x")` give a module as a value, and
    /// bring in what is taken from it where they stand.
    pub(super) fn bring_all(&mut self, module: &StringLiteral, call: Span) {
        // As written it has quotes, so no name in the code is it.
        let written = self.text(module.span);
        let module = self.module(module);
        let mut names = if self.bound.0 == call { std::mem::take(&mut self.bound.1) } else { vec![] };
        if names.is_empty() {
            names.push(("*", written));
        }
        // What a function takes out is its own, and no other place's.
        if self.out.is_within(|k| matches!(k, Kind::Function | Kind::Closure)) {
            names.iter_mut().for_each(|n| n.1 = if n.0 == "*" { written } else { "" });
        }
        let line = self.line(call.start);
        self.out.import(module, &names, line, false);
        self.module = self.out.next();
        self.leaf(Kind::Name, module, MODULE, call);
    }

    /// The names a pattern takes out of a module: (name there, name here).
    pub(super) fn taken<'a>(&self, pattern: &BindingPattern<'a>) -> Vec<(&'s str, &'s str)> {
        let here = |p: &BindingPattern<'a>| match p {
            BindingPattern::BindingIdentifier(id) => self.text(id.span),
            _ => "",
        };
        match pattern {
            BindingPattern::ObjectPattern(o) => o.properties.iter().filter(|p| !p.computed).map(|p| {
                let value = match &p.value {
                    BindingPattern::AssignmentPattern(a) => &a.left,
                    other => other,
                };
                (self.key(&p.key, false), here(value))
            }).collect(),
            other => Some(here(other)).filter(|n| !n.is_empty()).map(|n| ("*", n)).into_iter().collect(),
        }
    }

    /// `import("./x").then(({ name }) => …)`: what the function takes is the
    /// module. Returns that parameter.
    pub(super) fn then<'b, 'a>(&mut self, it: &'b CallExpression<'a>) -> Option<&'b FormalParameter<'a>> {
        let Expression::StaticMemberExpression(callee) = &it.callee else { return None };
        let Expression::ImportExpression(import) = callee.object.without_parentheses() else { return None };
        if callee.property.name != "then" || !matches!(import.source, Expression::StringLiteral(_)) {
            return None;
        }
        let param = match it.arguments.first()? {
            Argument::ArrowFunctionExpression(f) => f.params.items.first(),
            Argument::FunctionExpression(f) => f.params.items.first(),
            _ => None,
        }?;
        if matches!(param.pattern, BindingPattern::ObjectPattern(_)) {
            let names = self.taken(&param.pattern).into_iter().map(|n| (n.0, "")).collect();
            self.bound = (import.span, names);
        }
        Some(param)
    }

    pub(super) fn dynamic_import<'a>(&mut self, it: &ImportExpression<'a>) {
        if let Expression::StringLiteral(module) = &it.source {
            return self.bring_all(module, it.span);
        }
        self.add(Kind::Call, "", "", it.span, |r| walk::walk_import_expression(r, it));
    }

    /// `import("./x").T` may name anything of the module.
    pub(super) fn import_type<'a>(&mut self, it: &TSImportType<'a>) {
        let (module, line) = (self.module(&it.source), self.line(it.span.start));
        self.out.import(module, &[("*", "")], line, false);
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
