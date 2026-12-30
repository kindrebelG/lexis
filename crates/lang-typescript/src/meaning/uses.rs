//! Calls, reads, writes and type mentions.

use super::*;

impl<'s> Reader<'s> {
    pub(super) fn call<'a>(&mut self, it: &CallExpression<'a>) {
        if matches!(&it.callee, Expression::Identifier(id) if id.name == "require")
            && let Some(Argument::StringLiteral(module)) = it.arguments.first()
        {
            return self.bring_all(module, it.span);
        }
        let (name, via) = self.target(&it.callee);
        let callee = without_chain(&it.callee);
        let handed = self.then(it);
        let id = self.add(Kind::Call, name, via, it.span, |r| {
            // What a method is called on may itself be a call.
            match object(callee) {
                Some(object) => r.visit_expression(object),
                None if name.is_empty() => r.visit_expression(&it.callee),
                None => {}
            }
            if let Some(param) = handed {
                r.handed = (param.span, r.module);
            }
            if let Some(arguments) = &it.type_arguments {
                r.visit_ts_type_parameter_instantiation(arguments);
            }
            r.visit_arguments(&it.arguments);
        });
        if via.is_empty() && matches!(callee, Expression::StaticMemberExpression(_) | Expression::PrivateFieldExpression(_)) {
            self.out.reached(id);
        }
    }

    /// `` css`…` `` calls `css`.
    pub(super) fn tagged<'a>(&mut self, it: &TaggedTemplateExpression<'a>) {
        let (name, via) = self.target(&it.tag);
        let id = self.add(Kind::Call, name, via, it.span, |r| {
            match object(&it.tag) {
                Some(object) => r.visit_expression(object),
                None if name.is_empty() => r.visit_expression(&it.tag),
                None => {}
            }
            r.visit_template_literal(&it.quasi);
        });
        if via.is_empty() && matches!(it.tag, Expression::StaticMemberExpression(_)) {
            self.out.reached(id);
        }
    }

    pub(super) fn make<'a>(&mut self, it: &NewExpression<'a>) {
        let (name, via) = self.target(&it.callee);
        self.add(Kind::Make, name, via, it.span, |r| {
            // `new a.B()` reads `a`, as calling `a.b()` does.
            if let Some(object) = object(&it.callee) {
                r.visit_expression(object);
            }
            if let Some(arguments) = &it.type_arguments {
                r.visit_ts_type_parameter_instantiation(arguments);
            }
            r.visit_arguments(&it.arguments);
        });
    }

    /// Using a component is calling it; `div` is not ours.
    pub(super) fn element<'a>(&mut self, it: &JSXOpeningElement<'a>) {
        let (name, via) = match &it.name {
            JSXElementName::IdentifierReference(id) => (self.text(id.span), ""),
            JSXElementName::MemberExpression(m) => (self.text(m.property.span), self.text(m.object.span())),
            _ => ("", ""),
        };
        let fill = |r: &mut Self| {
            // `<a.B>` reads `a`.
            if let JSXElementName::MemberExpression(m) = &it.name {
                r.element_root(&m.object);
            }
            if let Some(arguments) = &it.type_arguments {
                r.visit_ts_type_parameter_instantiation(arguments);
            }
            it.attributes.iter().for_each(|a| r.visit_jsx_attribute_item(a));
        };
        if name.starts_with(|c: char| c.is_uppercase()) {
            self.add(Kind::Call, name, via, it.span, fill);
        } else {
            fill(self);
        }
    }

    fn element_root<'a>(&mut self, of: &JSXMemberExpressionObject<'a>) {
        match of {
            JSXMemberExpressionObject::IdentifierReference(id) => self.visit_identifier_reference(id),
            JSXMemberExpressionObject::MemberExpression(m) => self.element_root(&m.object),
            JSXMemberExpressionObject::ThisExpression(_) => {}
        }
    }

    pub(super) fn member<'a>(&mut self, it: &MemberExpression<'a>) {
        let (object, property) = match it {
            MemberExpression::StaticMemberExpression(m) => (&m.object, m.property.span),
            MemberExpression::PrivateFieldExpression(m) => (&m.object, m.field.span),
            MemberExpression::ComputedMemberExpression(_) => return walk::walk_member_expression(self, it),
        };
        let (name, via) = (self.text(property), self.plain(object));
        self.add(Kind::Access, name, via, it.span(), |r| r.visit_expression(object));
    }

    pub(super) fn assignment<'a>(&mut self, it: &AssignmentExpression<'a>) {
        let (name, via) = self.written(it.left.as_simple_assignment_target());
        self.add(Kind::Change, name, via, it.span, |r| walk::walk_assignment_expression(r, it));
    }

    pub(super) fn update<'a>(&mut self, it: &UpdateExpression<'a>) {
        let (name, via) = self.written(Some(&it.argument));
        // `n++` reads what it changes.
        self.add(Kind::Change, name, via, it.span, |r| walk::walk_update_expression(r, it));
    }

    /// The name a value is written to.
    fn written<'a>(&self, to: Option<&SimpleAssignmentTarget<'a>>) -> (&'s str, &'s str) {
        match to {
            Some(SimpleAssignmentTarget::AssignmentTargetIdentifier(id)) => (self.text(id.span), ""),
            Some(SimpleAssignmentTarget::TSNonNullExpression(e)) => self.target(&e.expression),
            Some(SimpleAssignmentTarget::StaticMemberExpression(m)) => (self.text(m.property.span), self.plain(&m.object)),
            Some(SimpleAssignmentTarget::PrivateFieldExpression(m)) => (self.text(m.field.span), self.plain(&m.object)),
            _ => ("", ""),
        }
    }

    /// The name something goes by, and what it is reached through when that is
    /// a plain name too.
    pub(super) fn target<'a>(&self, of: &Expression<'a>) -> (&'s str, &'s str) {
        match of {
            Expression::Identifier(id) if id.name != "undefined" => (self.text(id.span), ""),
            Expression::Super(s) => (self.text(s.span), ""),
            Expression::StaticMemberExpression(m) => (self.text(m.property.span), self.plain(&m.object)),
            Expression::PrivateFieldExpression(m) => (self.text(m.field.span), self.plain(&m.object)),
            Expression::TSNonNullExpression(e) => self.target(&e.expression),
            Expression::ParenthesizedExpression(e) => self.target(&e.expression),
            Expression::AwaitExpression(e) => self.target(&e.argument),
            Expression::ChainExpression(c) => match &c.expression {
                ChainElement::StaticMemberExpression(m) => (self.text(m.property.span), self.plain(&m.object)),
                ChainElement::PrivateFieldExpression(m) => (self.text(m.field.span), self.plain(&m.object)),
                ChainElement::TSNonNullExpression(e) => self.target(&e.expression),
                _ => ("", ""),
            },
            _ => ("", ""),
        }
    }

    /// `this.orders` or `orders`, as written, but no call and no computed access.
    fn plain(&self, of: &Expression) -> &'s str {
        if is_plain(of) { self.text(of.span()) } else { "" }
    }

    pub(super) fn type_reference<'a>(&mut self, it: &TSTypeReference<'a>) {
        match &it.type_name {
            // `as const` names no type.
            TSTypeName::IdentifierReference(id) if id.name != "const" => self.leaf(Kind::TypeUse, &id.name, "", id.span),
            TSTypeName::QualifiedName(q) => {
                let (name, via) = (self.text(q.right.span), self.text(q.left.span()));
                self.add(Kind::TypeUse, name, via, q.span, |r| r.root(&q.left));
            }
            _ => {}
        }
        if let Some(arguments) = &it.type_arguments {
            self.visit_ts_type_parameter_instantiation(arguments);
        }
    }

    /// The `a` of `a.b.C`, which is read to get there.
    pub(super) fn root<'a>(&mut self, of: &TSTypeName<'a>) {
        match of {
            TSTypeName::IdentifierReference(id) => self.visit_identifier_reference(id),
            TSTypeName::QualifiedName(q) => self.root(&q.left),
            TSTypeName::ThisExpression(_) => {}
        }
    }

    /// `typeof orders.store` reads a value from where a type is expected.
    pub(super) fn type_query<'a>(&mut self, it: &TSTypeQuery<'a>) {
        match &it.expr_name {
            TSTypeQueryExprName::TSImportType(t) => self.import_type(t),
            TSTypeQueryExprName::IdentifierReference(id) => self.leaf(Kind::TypeUse, &id.name, "", id.span),
            TSTypeQueryExprName::QualifiedName(q) => self.value_path(q),
            TSTypeQueryExprName::ThisExpression(_) => {}
        }
        if let Some(arguments) = &it.type_arguments {
            self.visit_ts_type_parameter_instantiation(arguments);
        }
    }

    fn value_path<'a>(&mut self, q: &TSQualifiedName<'a>) {
        let (name, via) = (self.text(q.right.span), self.text(q.left.span()));
        self.add(Kind::Access, name, via, q.span, |r| match &q.left {
            TSTypeName::IdentifierReference(id) => r.visit_identifier_reference(id),
            TSTypeName::QualifiedName(left) => r.value_path(left),
            TSTypeName::ThisExpression(_) => {}
        });
    }
}

fn without_chain<'b, 'a>(e: &'b Expression<'a>) -> &'b Expression<'a> {
    match e {
        Expression::ChainExpression(c) => match &c.expression {
            ChainElement::TSNonNullExpression(e) => &e.expression,
            _ => e,
        },
        _ => e,
    }
}

/// What a callee is a member of.
fn object<'b, 'a>(e: &'b Expression<'a>) -> Option<&'b Expression<'a>> {
    match e {
        Expression::ChainExpression(c) => c.expression.as_member_expression().map(MemberExpression::object),
        e => e.as_member_expression().map(MemberExpression::object),
    }
}

fn is_plain(e: &Expression) -> bool {
    match e {
        Expression::Identifier(_) | Expression::ThisExpression(_) | Expression::Super(_) => true,
        Expression::StaticMemberExpression(m) => is_plain(&m.object),
        Expression::PrivateFieldExpression(m) => is_plain(&m.object),
        _ => false,
    }
}
