//! Declarations.

use super::*;

impl<'s> Reader<'s> {
    /// Members of a type are open to others unless they say otherwise.
    pub(super) fn declare(&mut self, kind: Kind, name: &str, private: bool, span: Span, fill: impl FnOnce(&mut Self)) {
        let member = matches!(self.out.current(), Kind::Type | Kind::Contract | Kind::Choice | Kind::Alias);
        let id = self.add(kind, name, "", span, fill);
        if member && !private && !name.starts_with('#') {
            self.out.publish(id);
        }
    }

    /// The name a member goes by, as written.
    pub(super) fn key(&self, key: &PropertyKey, computed: bool) -> &'s str {
        let span = key.span();
        if !computed {
            return unquote(self.text(span));
        }
        // Brackets and all, as in `[Symbol.iterator]`.
        let open = self.source[..span.start as usize].rfind('[').unwrap_or(span.start as usize);
        let close = self.source[span.end as usize..].find(']').map_or(span.end as usize, |at| span.end as usize + at + 1);
        &self.source[open..close]
    }

    /// `[KEY]: …` reads `KEY` where the member is declared, not inside it.
    fn computed<'a>(&mut self, key: &PropertyKey<'a>, computed: bool) {
        if computed {
            self.visit_property_key(key);
        }
    }

    /// What a declaration's type parameters must be, or are when left out.
    /// Held apart, so that none of it passes for the declaration's own type.
    pub(super) fn bounds<'a>(&mut self, of: Option<&TSTypeParameterDeclaration<'a>>) {
        let Some(of) = of else { return };
        if of.params.iter().all(|p| p.constraint.is_none() && p.default.is_none()) {
            return;
        }
        self.add(Kind::TypeUse, "", "", of.span, |r| of.params.iter().for_each(|p| walk_bounds(r, p)));
    }

    pub(super) fn class<'a>(&mut self, it: &Class<'a>) {
        let name = it.id.as_ref().map_or("", |id| self.text(id.span));
        self.declare(Kind::Type, name, false, it.span, |r| {
            r.visit_decorators(&it.decorators);
            r.bounds(it.type_parameters.as_deref());
            if let Some(heritage) = &it.heritage {
                r.extends(heritage);
            }
            for one in &it.implements {
                r.parent(&one.expression, one.type_arguments.as_deref());
            }
            r.visit_class_body(&it.body);
        });
    }

    fn extends<'a>(&mut self, it: &ClassHeritage<'a>) {
        let (name, via) = self.target(&it.expression);
        self.add(Kind::Parent, name, via, it.expression.span(), |r| {
            // `extends a.B` reads `a`.
            if let Some(member) = it.expression.as_member_expression() {
                r.visit_expression(member.object());
            }
        });
        if let Some(arguments) = &it.type_arguments {
            self.visit_ts_type_parameter_instantiation(arguments);
        }
    }

    /// A type this one extends or fulfils, written as a type.
    fn parent<'a>(&mut self, of: &TSTypeName<'a>, arguments: Option<&TSTypeParameterInstantiation<'a>>) {
        let (name, via) = match (of, arguments) {
            (TSTypeName::QualifiedName(q), None) => (self.text(q.right.span), self.text(q.left.span())),
            _ => (self.text(of.span()), ""),
        };
        self.add(Kind::Parent, name, via, of.span(), |r| {
            if let TSTypeName::QualifiedName(q) = of {
                r.root(&q.left);
            }
            if let Some(arguments) = arguments {
                r.visit_ts_type_parameter_instantiation(arguments);
            }
        });
    }

    /// What another name stands for. A type made as `A & B` extends both.
    pub(super) fn aliased<'a>(&mut self, of: &TSType<'a>) {
        match of {
            TSType::TSIntersectionType(all) => all.types.iter().for_each(|t| self.joined(t)),
            TSType::TSParenthesizedType(p) => self.aliased(&p.type_annotation),
            other => self.visit_ts_type(other),
        }
    }

    /// One side of `A & B`.
    fn joined<'a>(&mut self, of: &TSType<'a>) {
        match of {
            TSType::TSTypeReference(t) => {
                // `Readonly<A>` has what `A` has.
                let kept = matches!(&t.type_name, TSTypeName::IdentifierReference(id) if ["Readonly", "Required", "Partial"].contains(&id.name.as_str()));
                match t.type_arguments.as_deref().filter(|_| kept).and_then(|a| a.params.first()) {
                    Some(inner) => self.joined(inner),
                    None => self.parent(&t.type_name, t.type_arguments.as_deref()),
                }
            }
            other => self.aliased(other),
        }
    }

    pub(super) fn interface<'a>(&mut self, it: &TSInterfaceDeclaration<'a>) {
        self.declare(Kind::Contract, &it.id.name, false, it.span, |r| {
            r.bounds(it.type_parameters.as_deref());
            for one in &it.extends {
                r.parent(&one.type_name, one.type_arguments.as_deref());
            }
            r.visit_ts_interface_body(&it.body);
        });
    }

    pub(super) fn field_signature<'a>(&mut self, it: &TSPropertySignature<'a>) {
        self.computed(&it.key, it.computed);
        let name = self.key(&it.key, it.computed);
        self.declare(Kind::Field, name, false, it.span, |r| {
            r.promise_type(it.type_annotation.as_deref(), it.optional);
            if let Some(t) = &it.type_annotation {
                r.visit_ts_type_annotation(t);
            }
        });
    }

    pub(super) fn method_signature<'a>(&mut self, it: &TSMethodSignature<'a>) {
        self.computed(&it.key, it.computed);
        let name = self.key(&it.key, it.computed);
        self.declare(Kind::Function, name, false, it.span, |r| {
            r.bounds(it.type_parameters.as_deref());
            r.signature(it.this_param.as_deref(), &it.params, it.return_type.as_deref());
        });
    }

    /// What a function takes and gives back, as written.
    fn promise<'a>(&mut self, params: &FormalParameters<'a>, gives: Option<&TSTypeAnnotation<'a>>) {
        let written = |t: Option<&TSTypeAnnotation<'a>>| t.map_or("any", |t| self.text(t.type_annotation.span()));
        let mut takes: Vec<String> = params.items.iter().map(|p| {
            let spared = if p.optional || p.initializer.is_some() { "?" } else { "" };
            match (&p.type_annotation, &p.pattern) {
                // Without a type, the names it takes out are all there is to go by.
                (None, BindingPattern::ObjectPattern(o)) => {
                    let names: Vec<&str> = o.properties.iter().map(|p| self.key(&p.key, p.computed)).collect();
                    format!("{{ {} }}{spared}", names.join(", "))
                }
                (t, _) => format!("{}{spared}", written(t.as_deref())),
            }
        }).collect();
        takes.extend(params.rest.iter().map(|r| format!("...{}?", written(r.type_annotation.as_deref()))));
        let gives = gives.map_or("", |t| self.text(t.type_annotation.span()));
        self.out.promise(&takes, gives);
    }

    /// The type of what is no function.
    fn promise_type<'a>(&mut self, of: Option<&TSTypeAnnotation<'a>>, optional: bool) {
        if let Some(t) = of {
            let written = format!("{}{}", self.text(t.type_annotation.span()), if optional { "?" } else { "" });
            self.out.promise(&[], &written);
        }
    }

    fn signature<'a>(&mut self, this: Option<&TSThisParameter<'a>>, params: &FormalParameters<'a>, gives: Option<&TSTypeAnnotation<'a>>) {
        if let Some(this) = this {
            self.visit_ts_this_parameter(this);
        }
        self.promise(params, gives);
        self.parameters(params);
        if let Some(gives) = gives {
            self.visit_ts_type_annotation(gives);
        }
    }

    /// Everything of a function but its name and type parameters.
    fn body<'a>(&mut self, it: &Function<'a>) {
        self.signature(it.this_param.as_deref(), &it.params, it.return_type.as_deref());
        if let Some(body) = &it.body {
            self.visit_function_body(body);
        }
    }

    /// A function with a name declares it; any other is a closure.
    pub(super) fn function<'a>(&mut self, it: &Function<'a>) {
        let named = it.id.as_ref().filter(|_| matches!(it.r#type, FunctionType::FunctionDeclaration | FunctionType::TSDeclareFunction));
        let Some(id) = named else {
            self.add(Kind::Closure, "", "", it.span, |r| {
                r.generics(it.type_parameters.as_deref());
                r.body(it);
            });
            return;
        };
        self.declare(Kind::Function, &id.name, false, it.span, |r| {
            r.bounds(it.type_parameters.as_deref());
            r.body(it);
        });
    }

    fn generics<'a>(&mut self, it: Option<&TSTypeParameterDeclaration<'a>>) {
        if let Some(it) = it {
            self.visit_ts_type_parameter_declaration(it);
        }
    }

    pub(super) fn arrow<'a>(&mut self, it: &ArrowFunctionExpression<'a>) {
        self.generics(it.type_parameters.as_deref());
        self.promise(&it.params, it.return_type.as_deref());
        // `x => x` has a name where others have a list of parameters.
        let takes_a_module = it.params.items.first().is_some_and(|p| p.span == self.handed.0);
        if self.text(it.params.span).starts_with('(') || takes_a_module {
            self.parameters(&it.params);
        } else {
            it.params.items.iter().for_each(|p| self.visit_binding_pattern(&p.pattern));
        }
        if let Some(gives) = &it.return_type {
            self.visit_ts_type_annotation(gives);
        }
        self.visit_arrow_function_body(&it.body);
    }

    /// `const save = () => …` declares a function, whatever the syntax says.
    /// False when the value is no function.
    fn named_function<'a>(&mut self, name: &str, value: Option<&Expression<'a>>, span: Span, said: impl FnOnce(&mut Self)) -> bool {
        match value {
            Some(Expression::ArrowFunctionExpression(f)) => {
                self.add(Kind::Function, name, "", span, |r| {
                    r.arrow(f);
                    said(r);
                });
            }
            Some(Expression::FunctionExpression(f)) if !f.generator => {
                self.add(Kind::Function, name, "", span, |r| {
                    if let Some(id) = &f.id {
                        r.visit_binding_identifier(id);
                    }
                    r.generics(f.type_parameters.as_deref());
                    r.body(f);
                    said(r);
                });
            }
            _ => return false,
        }
        true
    }

    pub(super) fn variable<'a>(&mut self, it: &VariableDeclarator<'a>) {
        let local = self.out.is_within(|k| matches!(k, Kind::Function | Kind::Closure));
        let kind = if local { Kind::Local } else { Kind::Constant };
        let name = self.text(it.id.span());
        let said = |r: &mut Self| {
            if let Some(t) = &it.type_annotation {
                r.visit_ts_type_annotation(t);
            }
        };
        if self.named_function(unquote(name), it.init.as_ref(), it.span, said) {
            return;
        }
        let value = |r: &mut Self| {
            said(r);
            if let Some(init) = &it.init {
                let waited = match init.without_parentheses() {
                    Expression::AwaitExpression(e) => e.argument.without_parentheses(),
                    other => other,
                };
                if matches!(waited, Expression::ImportExpression(_) | Expression::CallExpression(_)) {
                    r.bound = (waited.span(), r.taken(&it.id));
                }
                r.visit_expression(init);
            }
        };
        match &it.id {
            BindingPattern::BindingIdentifier(_) => self.declare(kind, name, false, it.span, value),
            pattern => {
                self.add(kind, "", "", it.span, |r| {
                    value(r);
                    match pattern {
                        BindingPattern::ObjectPattern(p) => r.parts(kind, p),
                        // Outside a function, others may ask for these too.
                        BindingPattern::ArrayPattern(p) if !local => r.items(kind, p),
                        other => r.defaults(other),
                    }
                });
            }
        }
    }

    /// The names a list is taken apart into.
    fn items<'a>(&mut self, kind: Kind, pattern: &ArrayPattern<'a>) {
        let rest = pattern.rest.iter().map(|r| &r.argument);
        for here in pattern.elements.iter().flatten().chain(rest) {
            match here {
                BindingPattern::BindingIdentifier(id) => {
                    self.add(kind, self.text(id.span), "", id.span, |_| {});
                }
                BindingPattern::ObjectPattern(p) => self.parts(kind, p),
                BindingPattern::ArrayPattern(p) => self.items(kind, p),
                BindingPattern::AssignmentPattern(_) => self.defaults(here),
            }
        }
    }

    /// The names a pattern takes out of what is around it.
    fn parts<'a>(&mut self, kind: Kind, pattern: &ObjectPattern<'a>) {
        for p in &pattern.properties {
            self.computed(&p.key, p.computed);
            let (here, default) = match &p.value {
                BindingPattern::AssignmentPattern(a) => (&a.left, Some(&a.right)),
                other => (other, None),
            };
            let part = if p.shorthand { self.text(here.span()) } else { unquote(self.key(&p.key, p.computed)) };
            let nested = match here {
                BindingPattern::ObjectPattern(inner) => Some(inner),
                _ => None,
            };
            let name = if nested.is_some() { "" } else { self.text(here.span()) };
            let span = if p.shorthand { here.span() } else { p.span };
            self.add(kind, name, "", span, |r| {
                r.leaf(Kind::Access, part, AROUND, span);
                match nested {
                    Some(inner) => r.parts(kind, inner),
                    None => r.defaults(here),
                }
                if let Some(default) = default {
                    r.visit_expression(default);
                }
            });
        }
        if let Some(BindingPattern::BindingIdentifier(id)) = pattern.rest.as_ref().map(|r| &r.argument) {
            self.add(kind, self.text(id.span), "", id.span, |_| {});
        }
    }

    /// A shorthand here brings in nothing of its own; only its default is read.
    pub(super) fn pattern_property<'a>(&mut self, it: &BindingProperty<'a>) {
        if !it.shorthand {
            self.computed(&it.key, it.computed);
            self.visit_binding_pattern(&it.value);
        } else if let BindingPattern::AssignmentPattern(a) = &it.value {
            self.visit_expression(&a.right);
        }
    }

    /// What a pattern that names nothing here still reads.
    fn defaults<'a>(&mut self, pattern: &BindingPattern<'a>) {
        match pattern {
            BindingPattern::AssignmentPattern(a) => {
                self.defaults(&a.left);
                self.visit_expression(&a.right);
            }
            BindingPattern::ArrayPattern(p) => p.elements.iter().flatten().for_each(|e| self.defaults(e)),
            BindingPattern::ObjectPattern(p) => p.properties.iter().for_each(|p| {
                self.computed(&p.key, p.computed);
                self.defaults(&p.value);
            }),
            BindingPattern::BindingIdentifier(id) => self.out.takes(self.text(id.span)),
        }
    }

    pub(super) fn parameters<'a>(&mut self, it: &FormalParameters<'a>) {
        for p in &it.items {
            self.parameter(p);
        }
        if let Some(rest) = &it.rest {
            self.add(Kind::Param, "", "", rest.span, |r| {
                r.visit_decorators(&rest.decorators);
                if let Some(t) = &rest.type_annotation {
                    r.visit_ts_type_annotation(t);
                }
            });
        }
    }

    fn parameter<'a>(&mut self, it: &FormalParameter<'a>) {
        let name = match &it.pattern {
            BindingPattern::BindingIdentifier(id) => self.text(id.span),
            _ => "",
        };
        let id = self.add(Kind::Param, name, "", it.span, |r| {
            r.visit_decorators(&it.decorators);
            if let Some(t) = &it.type_annotation {
                r.visit_ts_type_annotation(t);
            }
            if let Some(value) = &it.initializer {
                r.visit_expression(value);
            }
            match &it.pattern {
                BindingPattern::ObjectPattern(p) => r.parts(Kind::Local, p),
                other => r.defaults(other),
            }
        });
        if self.handed.0 == it.span {
            self.out.like(id, self.handed.1);
        }
        // `constructor(private store: Store)` declares a field too.
        if it.accessibility.is_some() || it.readonly {
            self.out.publish(id);
        }
    }

    pub(super) fn method<'a>(&mut self, it: &MethodDefinition<'a>) {
        self.visit_decorators(&it.decorators);
        self.computed(&it.key, it.computed);
        let name = self.key(&it.key, it.computed);
        let start = it.decorators.last().map_or(it.span.start, |d| self.after_space(d.span.end));
        self.declare(Kind::Function, name, hidden(it.accessibility), Span::new(start, it.span.end), |r| {
            r.bounds(it.value.type_parameters.as_deref());
            r.body(&it.value);
        });
    }

    fn after_space(&self, at: u32) -> u32 {
        let rest = &self.source[at as usize..];
        at + (rest.len() - rest.trim_start().len()) as u32
    }

    pub(super) fn property<'a>(&mut self, it: &PropertyDefinition<'a>) {
        self.computed(&it.key, it.computed);
        let name = self.key(&it.key, it.computed);
        self.field(name, hidden(it.accessibility), it.span, &it.decorators, it.type_annotation.as_deref(), it.value.as_ref());
    }

    pub(super) fn accessor<'a>(&mut self, it: &AccessorProperty<'a>) {
        self.computed(&it.key, it.computed);
        let name = self.key(&it.key, it.computed);
        self.field(name, hidden(it.accessibility), it.span, &it.decorators, it.type_annotation.as_deref(), it.value.as_ref());
    }

    fn field<'a>(&mut self, name: &str, private: bool, span: Span, decorators: &[Decorator<'a>], said: Option<&TSTypeAnnotation<'a>>, value: Option<&Expression<'a>>) {
        let around = |r: &mut Self| {
            decorators.iter().for_each(|d| r.visit_decorator(d));
            if let Some(t) = said {
                r.visit_ts_type_annotation(t);
            }
        };
        if self.named_function(name, value, span, around) {
            return;
        }
        self.declare(Kind::Field, name, private, span, |r| {
            r.promise_type(said, value.is_some());
            around(r);
            if let Some(value) = value {
                r.visit_expression(value);
            }
        });
    }

    /// `{ save() {} }` declares a function as a class would.
    pub(super) fn object_property<'a>(&mut self, it: &ObjectProperty<'a>) {
        match &it.value {
            Expression::FunctionExpression(f) if it.method || it.kind != PropertyKind::Init => {
                self.computed(&it.key, it.computed);
                let name = self.key(&it.key, it.computed);
                self.declare(Kind::Function, name, false, it.span, |r| r.body(f));
            }
            value => {
                self.computed(&it.key, it.computed);
                self.visit_expression(value);
            }
        }
    }

    pub(super) fn enumeration<'a>(&mut self, it: &TSEnumDeclaration<'a>) {
        self.declare(Kind::Choice, &it.id.name, false, it.span, |r| {
            for m in &it.body.members {
                let written = r.text(m.id.span());
                match &m.initializer {
                    Some(value) => r.declare(Kind::Variant, unquote(written), false, m.span, |r| r.visit_expression(value)),
                    None if matches!(m.id, TSEnumMemberName::Identifier(_)) => r.leaf(Kind::Variant, written, "", m.span),
                    None => {}
                }
            }
        });
    }

    /// `namespace A.B` is one space with a dotted name.
    pub(super) fn namespace<'a>(&mut self, it: &TSNamespaceDeclaration<'a>) {
        let mut inner = it;
        while let TSNamespaceDeclarationBody::TSNamespaceDeclaration(next) = &inner.body {
            inner = next;
        }
        let name = self.text(Span::new(it.id.span.start, inner.id.span.end));
        self.declare(Kind::Space, name, false, it.span, |r| r.visit_ts_namespace_declaration_body(&inner.body));
    }
}

fn hidden(access: Option<TSAccessibility>) -> bool {
    access.is_some_and(|a| a != TSAccessibility::Public)
}
