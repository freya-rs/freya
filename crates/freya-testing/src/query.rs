use std::{
    any::{
        Any,
        TypeId,
    },
    cell::RefCell,
    rc::Rc,
};

use freya_core::{
    elements::{
        label::LabelElement,
        paragraph::ParagraphElement,
    },
    integration::*,
};

use crate::TestingNode;

type Predicate<'a> = dyn Fn(&TestingNode, &dyn ElementExt) -> bool + 'a;
type TextPredicate<'a> = dyn Fn(&str) -> bool + 'a;

enum Matcher<'a> {
    Text(&'a str),
    TextIncludes(&'a str),
    TextMatching(Box<TextPredicate<'a>>),
    Role(AccessibilityRole),
    RoleAndName(AccessibilityRole, &'a str),
    Type(TypeId, &'static str),
    Predicate(&'a str, Box<Predicate<'a>>),
}

/// Describes what to match in a [TestingQuery]. A selector can be reused across searches.
pub struct Selector<'a>(Matcher<'a>);

/// Selectors for searching the app tree or a node's descendants.
pub mod find {
    use std::any::{
        TypeId,
        type_name,
    };

    use freya_core::{
        element::ElementExt,
        prelude::AccessibilityRole,
    };

    use crate::{
        TestingNode,
        query::{
            Matcher,
            Selector,
        },
    };

    /// Matches a label or paragraph whose text is exactly `text`.
    pub fn text(text: &str) -> Selector<'_> {
        Selector(Matcher::Text(text))
    }

    /// Matches a label or paragraph containing the literal substring `substring`.
    pub fn text_includes(substring: &str) -> Selector<'_> {
        Selector(Matcher::TextIncludes(substring))
    }

    /// Matches a label or paragraph whose text satisfies `predicate`.
    pub fn text_matching<'a>(predicate: impl Fn(&str) -> bool + 'a) -> Selector<'a> {
        Selector(Matcher::TextMatching(Box::new(predicate)))
    }

    /// Matches an element by its accessibility role.
    pub fn role(role: AccessibilityRole) -> Selector<'static> {
        Selector(Matcher::Role(role))
    }

    /// Matches an element by its accessibility role and exact accessible name.
    pub fn role_and_name(role: AccessibilityRole, name: &str) -> Selector<'_> {
        Selector(Matcher::RoleAndName(role, name))
    }

    /// Matches a concrete rendered element type, not the component that renders it.
    pub fn element_type<T: ElementExt>() -> Selector<'static> {
        Selector(Matcher::Type(TypeId::of::<T>(), type_name::<T>()))
    }

    /// Matches nodes with a custom predicate. The description is used in query failures.
    pub fn predicate<'a>(
        description: &'a str,
        predicate: impl Fn(&TestingNode, &dyn ElementExt) -> bool + 'a,
    ) -> Selector<'a> {
        Selector(Matcher::Predicate(description, Box::new(predicate)))
    }
}

/// A selector bound to a test tree or to the descendants of a test node.
/// Each operation searches the current tree without processing events or filtering by visibility.
pub struct TestingQuery<'a> {
    tree: &'a Rc<RefCell<Tree>>,
    scope: Option<NodeId>,
    selector: &'a Selector<'a>,
}

impl<'a> TestingQuery<'a> {
    pub(crate) fn new(
        tree: &'a Rc<RefCell<Tree>>,
        scope: Option<NodeId>,
        selector: &'a Selector<'a>,
    ) -> Self {
        Self {
            tree,
            scope,
            selector,
        }
    }

    /// Returns the only matching node.
    ///
    /// # Panics
    /// Panics if there are no matches or more than one.
    #[track_caller]
    pub fn get(&self) -> TestingNode {
        if let Some(node) = self.find() {
            return node;
        }
        self.fail(0)
    }

    /// Returns the only matching node or `None` if no node matches.
    ///
    /// # Panics
    /// Panics if more than one node matches. Use [Self::all] for multiple matches.
    #[track_caller]
    pub fn find(&self) -> Option<TestingNode> {
        let mut first = None;
        let mut count = 0;
        self.visit(|id| {
            first = first.or(Some(id));
            count += 1;
            false
        });
        if count > 1 {
            self.fail(count);
        }
        first.map(|id| self.node(id))
    }

    /// Returns the first matching node in depth-first tree order, if any.
    pub fn first(&self) -> Option<TestingNode> {
        let mut first = None;
        self.visit(|id| {
            first = Some(id);
            true
        });
        first.map(|id| self.node(id))
    }

    /// Counts all matching nodes.
    pub fn count(&self) -> usize {
        let mut count = 0;
        self.visit(|_| {
            count += 1;
            false
        });
        count
    }

    /// Returns all matching nodes in depth-first tree order.
    pub fn all(&self) -> Vec<TestingNode> {
        let mut nodes = Vec::new();
        self.visit(|id| {
            nodes.push(self.node(id));
            false
        });
        nodes
    }

    fn node(&self, id: NodeId) -> TestingNode {
        TestingNode {
            tree: self.tree.clone(),
            id,
        }
    }

    fn visit(&self, mut matched: impl FnMut(NodeId) -> bool) {
        let tree = self.tree.borrow();
        let mut pending = Vec::new();
        if let Some(scope) = self.scope {
            if let Some(children) = tree.children.get(&scope) {
                pending.extend(children.iter().rev().copied());
            }
        } else {
            pending.push(NodeId::ROOT);
        }

        while let Some(id) = pending.pop() {
            let Some(element) = tree.elements.get(&id) else {
                continue;
            };
            let matches = match &self.selector.0 {
                Matcher::Text(text) => {
                    with_text(element.as_ref(), |actual| actual == *text).unwrap_or(false)
                }
                Matcher::TextIncludes(substring) => {
                    with_text(element.as_ref(), |actual| actual.contains(*substring))
                        .unwrap_or(false)
                }
                Matcher::TextMatching(predicate) => {
                    with_text(element.as_ref(), predicate.as_ref()).unwrap_or(false)
                }
                Matcher::Role(role) => role_of(id, element.as_ref()) == *role,
                Matcher::RoleAndName(role, name) => {
                    role_of(id, element.as_ref()) == *role
                        && tree.layout.get(&id).is_some_and(|layout| {
                            let node = AccessibilityTree::create_node(id, layout, &tree, "");
                            let actual_name = if node.role() == AccessibilityRole::Label {
                                node.value()
                            } else {
                                node.label()
                            };
                            actual_name == Some(*name)
                        })
                }
                Matcher::Type(type_id, _) => element.as_ref().type_id() == *type_id,
                Matcher::Predicate(_, predicate) => predicate(&self.node(id), element.as_ref()),
            };
            if matches && matched(id) {
                break;
            }
            if let Some(children) = tree.children.get(&id) {
                pending.extend(children.iter().rev().copied());
            }
        }
    }

    #[track_caller]
    fn fail(&self, count: usize) -> ! {
        let description = match &self.selector.0 {
            Matcher::Text(text) => format!("text {text:?}"),
            Matcher::TextIncludes(substring) => format!("text containing {substring:?}"),
            Matcher::TextMatching(_) => "text predicate".to_owned(),
            Matcher::Role(role) => format!("role {role:?}"),
            Matcher::RoleAndName(role, name) => format!("role {role:?} and name {name:?}"),
            Matcher::Type(_, name) => format!("element type {name}"),
            Matcher::Predicate(description, _) => (*description).to_owned(),
        };
        let scope = if self.scope.is_some() {
            " in node descendants"
        } else {
            ""
        };
        panic!(
            "Expected one node matching {description}{scope}, found {count}. Use all() for multiple matches."
        );
    }
}

fn role_of(id: NodeId, element: &dyn ElementExt) -> AccessibilityRole {
    if id == NodeId::ROOT {
        AccessibilityRole::Window
    } else {
        element.accessibility().builder.role()
    }
}

pub(crate) fn with_text<T>(element: &dyn ElementExt, read: impl FnOnce(&str) -> T) -> Option<T> {
    let element = element as &dyn Any;
    if let Some(label) = element.downcast_ref::<LabelElement>() {
        Some(read(&label.text))
    } else {
        let paragraph = element.downcast_ref::<ParagraphElement>()?;
        let text = paragraph
            .spans
            .iter()
            .map(|span| span.text.as_ref())
            .collect::<String>();
        Some(read(&text))
    }
}
