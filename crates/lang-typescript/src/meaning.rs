//! What TypeScript syntax means: a walk over what oxc parsed, in reading order.

use lexis_tree::{Builder, Kind, Unit, AROUND, MODULE};
use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_ast_visit::{walk, Visit};
use oxc_parser::{ParseOptions, Parser};
use oxc_span::{GetSpan, SourceType, Span};
use oxc_syntax::scope::ScopeFlags;
use std::borrow::Cow;
use modules::unquote;

mod declared;
mod modules;
mod recover;
mod uses;

/// Deeper than people write; generated code can go on until the stack ends.
const DEEPEST: u32 = 600;

/// oxc's parser recurses once per level of nesting and has no limit of its own,
/// so the stack is made to fit the worst a file of this size could hold. Only
/// what gets used is ever mapped to memory.
const STACK_PER_BYTE: usize = 1024;
const MOST_STACK: usize = 1 << 30;

/// Broken blocks to leave out before giving up on a file.
const TRIES: usize = 16;

pub fn read(path: &str, source: &str) -> Option<Unit> {
    let need = source.len().saturating_mul(STACK_PER_BYTE).clamp(1 << 20, MOST_STACK);
    stacker::maybe_grow(need, need, || Some(read_what_can_be(path, source)))
}

/// oxc gives nothing at all for some errors. The block around one is then
/// blanked, which keeps every line where it was, and the rest is read again.
fn read_what_can_be(path: &str, source: &str) -> Unit {
    let mut text = Cow::Borrowed(source);
    for _ in 0..TRIES {
        let arena = Allocator::default();
        let options = ParseOptions { allow_return_outside_function: true, ..ParseOptions::default() };
        let parsed = Parser::new(&arena, &text, source_type(path)).with_options(options).parse();
        if !parsed.fatal_error {
            let mut reader = Reader::new(&text);
            if !parsed.diagnostics.is_empty() || matches!(text, Cow::Owned(_)) {
                reader.out.mark_partial();
            }
            reader.visit_program(&parsed.program);
            return reader.out.finish();
        }
        let at = parsed.diagnostics.iter().find_map(|d| d.labels.first()).map_or(text.len(), |l| l.offset() as usize);
        let Some(rest) = recover::without_block(&text, at) else { break };
        text = Cow::Owned(rest);
    }
    let mut out = Builder::new(source.lines().count() as u32);
    out.mark_partial();
    out.finish()
}

fn source_type(path: &str) -> SourceType {
    if path.ends_with(".d.ts") {
        SourceType::d_ts()
    } else if [".ts", ".mts", ".cts"].iter().any(|e| path.ends_with(e)) {
        // `<T>x` is a cast here and markup everywhere else.
        SourceType::ts().with_unambiguous(true)
    } else {
        SourceType::tsx().with_unambiguous(true)
    }
}

struct Reader<'s> {
    source: &'s str,
    out: Builder,
    /// Where each line starts.
    starts: Vec<u32>,
    depth: u32,
    /// A module about to be brought in, and the names taken from it: (name
    /// there, name here).
    bound: (Span, Vec<(&'s str, &'s str)>),
    /// The node that stood for the last module written as a value.
    module: u32,
    /// The parameter a module is about to be handed to, and its node.
    handed: (Span, u32),
}

impl<'s> Reader<'s> {
    fn new(source: &'s str) -> Self {
        let starts = std::iter::once(0).chain(source.match_indices('\n').map(|(at, _)| at as u32 + 1)).collect();
        let out = Builder::new(source.lines().count() as u32);
        Reader { source, out, starts, depth: 0, bound: (Span::default(), vec![]), module: 0, handed: (Span::default(), 0) }
    }

    fn text(&self, span: Span) -> &'s str {
        &self.source[span.start as usize..span.end as usize]
    }

    fn line(&self, at: u32) -> u32 {
        self.starts.partition_point(|s| *s <= at) as u32
    }

    /// Add a node, with what `fill` adds inside it.
    fn add(&mut self, kind: Kind, name: &str, via: &str, span: Span, fill: impl FnOnce(&mut Self)) -> u32 {
        let lines = (self.line(span.start), self.line(span.end));
        let id = self.out.open(kind, name, via, lines);
        fill(self);
        self.out.close(id);
        id
    }

    fn leaf(&mut self, kind: Kind, name: &str, via: &str, span: Span) {
        self.add(kind, name, via, span, |_| {});
    }

    /// Values only count where they are weighed.
    fn value(&mut self, span: Span) {
        if self.out.current() == Kind::Weigh {
            self.leaf(Kind::Value, unquote(self.text(span)), "", span);
        }
    }

    /// Go one level further in, unless that is deeper than anyone writes.
    fn deeper(&mut self, go: impl FnOnce(&mut Self)) {
        if self.depth == DEEPEST {
            return self.out.mark_partial();
        }
        self.depth += 1;
        go(self);
        self.depth -= 1;
    }
}

impl<'a> Visit<'a> for Reader<'_> {
    fn visit_expression(&mut self, it: &Expression<'a>) {
        self.deeper(|r| walk::walk_expression(r, it));
    }

    fn visit_statement(&mut self, it: &Statement<'a>) {
        self.deeper(|r| r.statement(it));
    }

    fn visit_ts_type(&mut self, it: &TSType<'a>) {
        self.deeper(|r| walk::walk_ts_type(r, it));
    }

    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        if it.name != "undefined" {
            self.leaf(Kind::Name, &it.name, "", it.span);
        }
    }

    fn visit_binary_expression(&mut self, it: &BinaryExpression<'a>) {
        let sign = match it.operator.as_str() {
            "===" => "==",
            "!==" => "!=",
            sign => sign,
        };
        self.add(Kind::Weigh, sign, "", it.span, |r| walk::walk_binary_expression(r, it));
    }

    fn visit_logical_expression(&mut self, it: &LogicalExpression<'a>) {
        self.add(Kind::Weigh, it.operator.as_str(), "", it.span, |r| walk::walk_logical_expression(r, it));
    }

    fn visit_unary_expression(&mut self, it: &UnaryExpression<'a>) {
        self.add(Kind::Weigh, it.operator.as_str(), "", it.span, |r| walk::walk_unary_expression(r, it));
    }

    fn visit_string_literal(&mut self, it: &StringLiteral<'a>) {
        self.value(it.span);
    }

    fn visit_numeric_literal(&mut self, it: &NumericLiteral<'a>) {
        self.value(it.span);
    }

    fn visit_boolean_literal(&mut self, it: &BooleanLiteral) {
        self.value(it.span);
    }

    fn visit_null_literal(&mut self, it: &NullLiteral) {
        self.value(it.span);
    }

    fn visit_binding_identifier(&mut self, it: &BindingIdentifier<'a>) {
        self.leaf(Kind::Name, &it.name, "", it.span);
    }

    // Declarations

    fn visit_class(&mut self, it: &Class<'a>) {
        self.class(it);
    }

    fn visit_function(&mut self, it: &Function<'a>, _: ScopeFlags) {
        self.function(it);
    }

    fn visit_arrow_function_expression(&mut self, it: &ArrowFunctionExpression<'a>) {
        self.add(Kind::Closure, "", "", it.span, |r| r.arrow(it));
    }

    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        self.variable(it);
    }

    fn visit_method_definition(&mut self, it: &MethodDefinition<'a>) {
        self.method(it);
    }

    fn visit_property_definition(&mut self, it: &PropertyDefinition<'a>) {
        self.property(it);
    }

    fn visit_accessor_property(&mut self, it: &AccessorProperty<'a>) {
        self.accessor(it);
    }

    fn visit_object_property(&mut self, it: &ObjectProperty<'a>) {
        self.object_property(it);
    }

    fn visit_ts_interface_declaration(&mut self, it: &TSInterfaceDeclaration<'a>) {
        self.interface(it);
    }

    fn visit_ts_property_signature(&mut self, it: &TSPropertySignature<'a>) {
        self.field_signature(it);
    }

    fn visit_ts_method_signature(&mut self, it: &TSMethodSignature<'a>) {
        self.method_signature(it);
    }

    fn visit_ts_index_signature(&mut self, it: &TSIndexSignature<'a>) {
        self.leaf(Kind::Name, &it.parameter.name, "", it.parameter.span);
        self.visit_ts_type_annotation(&it.parameter.type_annotation);
        self.visit_ts_type_annotation(&it.type_annotation);
    }

    fn visit_ts_type_alias_declaration(&mut self, it: &TSTypeAliasDeclaration<'a>) {
        self.declare(Kind::Alias, &it.id.name, false, it.span, |r| {
            // The fields of `{ … }` speak for themselves.
            let written = r.text(it.type_annotation.span());
            if !written.contains('{') {
                r.out.promise(&[], written);
            }
            r.bounds(it.type_parameters.as_deref());
            r.aliased(&it.type_annotation);
        });
    }

    fn visit_ts_enum_declaration(&mut self, it: &TSEnumDeclaration<'a>) {
        self.enumeration(it);
    }

    fn visit_formal_parameters(&mut self, it: &FormalParameters<'a>) {
        self.parameters(it);
    }

    fn visit_ts_this_parameter(&mut self, it: &TSThisParameter<'a>) {
        self.add(Kind::Param, "", "", it.span, |r| walk::walk_ts_this_parameter(r, it));
    }

    // Mentions

    fn visit_ts_type_parameter(&mut self, it: &TSTypeParameter<'a>) {
        self.leaf(Kind::TypeUse, &it.name.name, "", it.name.span);
        walk_bounds(self, it);
    }

    fn visit_ts_mapped_type(&mut self, it: &TSMappedType<'a>) {
        self.leaf(Kind::TypeUse, &it.key.name, "", it.key.span);
        self.visit_ts_type(&it.constraint);
        for t in [&it.name_type, &it.type_annotation].into_iter().flatten() {
            self.visit_ts_type(t);
        }
    }

    fn visit_ts_type_reference(&mut self, it: &TSTypeReference<'a>) {
        self.type_reference(it);
    }

    fn visit_ts_type_query(&mut self, it: &TSTypeQuery<'a>) {
        self.type_query(it);
    }

    fn visit_ts_type_predicate(&mut self, it: &TSTypePredicate<'a>) {
        if let TSTypePredicateName::Identifier(name) = &it.parameter_name {
            self.leaf(Kind::Name, &name.name, "", name.span);
        }
        if let Some(t) = &it.type_annotation {
            self.visit_ts_type_annotation(t);
        }
    }

    fn visit_ts_named_tuple_member(&mut self, it: &TSNamedTupleMember<'a>) {
        self.add(Kind::Param, &it.label.name, "", it.span, |r| r.visit_ts_tuple_element(&it.element_type));
    }

    fn visit_ts_import_type(&mut self, it: &TSImportType<'a>) {
        self.import_type(it);
    }

    // Steps

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        self.call(it);
    }

    fn visit_import_expression(&mut self, it: &ImportExpression<'a>) {
        self.dynamic_import(it);
    }

    fn visit_tagged_template_expression(&mut self, it: &TaggedTemplateExpression<'a>) {
        self.tagged(it);
    }

    fn visit_new_expression(&mut self, it: &NewExpression<'a>) {
        self.make(it);
    }

    fn visit_jsx_opening_element(&mut self, it: &JSXOpeningElement<'a>) {
        self.element(it);
    }

    fn visit_jsx_closing_element(&mut self, _: &JSXClosingElement<'a>) {}

    fn visit_member_expression(&mut self, it: &MemberExpression<'a>) {
        self.member(it);
    }

    fn visit_assignment_expression(&mut self, it: &AssignmentExpression<'a>) {
        self.assignment(it);
    }

    fn visit_update_expression(&mut self, it: &UpdateExpression<'a>) {
        self.update(it);
    }

    fn visit_conditional_expression(&mut self, it: &ConditionalExpression<'a>) {
        self.add(Kind::Branch, "", "", it.span, |r| walk::walk_conditional_expression(r, it));
    }

    fn visit_await_expression(&mut self, it: &AwaitExpression<'a>) {
        self.add(Kind::Wait, "", "", it.span, |r| walk::walk_await_expression(r, it));
    }

    fn visit_binding_property(&mut self, it: &BindingProperty<'a>) {
        self.pattern_property(it);
    }

    fn visit_assignment_target_property_identifier(&mut self, it: &AssignmentTargetPropertyIdentifier<'a>) {
        if let Some(init) = &it.init {
            self.visit_expression(init);
        }
    }

    // Imports and exports

    fn visit_import_declaration(&mut self, it: &ImportDeclaration<'a>) {
        self.import(it);
    }

    fn visit_export_all_declaration(&mut self, it: &ExportAllDeclaration<'a>) {
        self.export_all(it);
    }

    fn visit_export_from_declaration(&mut self, it: &ExportFromDeclaration<'a>) {
        self.export_from(it);
    }

    fn visit_export_named_declaration(&mut self, it: &ExportNamedDeclaration<'a>) {
        self.export_list(it);
    }

    fn visit_export_declaration(&mut self, it: &ExportDeclaration<'a>) {
        self.export(false, |r| r.visit_declaration(&it.declaration));
    }

    fn visit_export_default_declaration(&mut self, it: &ExportDefaultDeclaration<'a>) {
        self.export(true, |r| r.visit_export_default_declaration_kind(&it.declaration));
    }

    fn visit_ts_export_assignment(&mut self, it: &TSExportAssignment<'a>) {
        self.export(true, |r| r.visit_expression(&it.expression));
    }

    fn visit_ts_namespace_export_declaration(&mut self, it: &TSNamespaceExportDeclaration<'a>) {
        self.leaf(Kind::Name, &it.id.name, "", it.id.span);
    }

    fn visit_ts_import_equals_declaration(&mut self, it: &TSImportEqualsDeclaration<'a>) {
        self.import_equals(it);
    }

    fn visit_ts_external_module_declaration(&mut self, it: &TSExternalModuleDeclaration<'a>) {
        let name = self.text(it.id.span);
        self.declare(Kind::Space, unquote(name), false, it.span, |r| {
            if let Some(body) = &it.body {
                r.visit_ts_module_block(body);
            }
        });
    }

    fn visit_ts_namespace_declaration(&mut self, it: &TSNamespaceDeclaration<'a>) {
        self.namespace(it);
    }
}

fn walk_bounds<'a>(reader: &mut Reader, it: &TSTypeParameter<'a>) {
    for bound in [&it.constraint, &it.default].into_iter().flatten() {
        reader.visit_ts_type(bound);
    }
}

impl<'s> Reader<'s> {
    fn statement<'a>(&mut self, it: &Statement<'a>) {
        let kind = match it {
            Statement::IfStatement(_) => Kind::Branch,
            Statement::SwitchStatement(_) => Kind::Match,
            Statement::ForStatement(_) | Statement::ForInStatement(_) | Statement::ForOfStatement(_) => Kind::Loop,
            Statement::WhileStatement(_) | Statement::DoWhileStatement(_) => Kind::Loop,
            Statement::ReturnStatement(_) => Kind::Return,
            Statement::ThrowStatement(_) => Kind::Raise,
            Statement::TryStatement(_) => Kind::Guard,
            _ => return walk::walk_statement(self, it),
        };
        self.add(kind, "", "", it.span(), |r| match it {
            // What a loop goes over is not a declaration of its own.
            Statement::ForInStatement(s) => r.over(&s.left, &s.right, &s.body),
            Statement::ForOfStatement(s) => r.over(&s.left, &s.right, &s.body),
            _ => walk::walk_statement(r, it),
        });
    }

    fn over<'a>(&mut self, left: &ForStatementLeft<'a>, right: &Expression<'a>, body: &Statement<'a>) {
        match left {
            ForStatementLeft::VariableDeclaration(d) => d.declarations.iter().for_each(|d| self.visit_binding_pattern(&d.id)),
            left => walk::walk_for_statement_left(self, left),
        }
        self.visit_expression(right);
        self.visit_statement(body);
    }
}
