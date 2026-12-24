//! React nodes held as values: what a context carries for its subtree to place
//! (`createContext<ReactNode>`), a provider scoped to the subtree it wraps,
//! and a portal's target (`createPortal(node, element)` into an element a
//! component holds).
//!
//! nsh's elements are made once, where they are placed, and a [`Slot`] can
//! only be placed by the component it was given to. A node that travels
//! (through a context, into another component's element) is therefore the
//! function that makes it: [`Node`], made again at each place, as React
//! makes an element per place.
//!
//! The generated components call this module; apps give a [`Node`] where a
//! component's context asks for one.

use std::{fmt, rc::Rc};

use nsh_core::element::{JsHost, JsIn, JsOwned, PropError, TsTypes};
use nsh_core::prelude::*;

/// A node to place: the function that makes it, or nothing (React's `null`).
/// Compared by pointer, so a context of one wakes its readers only when it
/// is given another.
#[derive(Clone, Default)]
pub struct Node(Option<Rc<dyn Fn() -> Vec<AnyElement>>>);

impl Node {
    /// A node `make` makes where it is placed: one element, or several (a
    /// fragment's), placed side by side with no node around them.
    pub fn new<E: IntoElements>(make: impl Fn() -> E + 'static) -> Self {
        Self(Some(Rc::new(move || make().into_elements())))
    }

    /// Nothing (React's `null`).
    pub fn none() -> Self {
        Self(None)
    }

    /// Whether there is one (JS truthiness of a node).
    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }

    /// Its elements, made here, untracked (what they read binds their own
    /// parts, not the place); none for nothing.
    pub fn elements(&self) -> Vec<AnyElement> {
        match &self.0 {
            Some(make) => untracked(|| make()),
            None => Vec::new(),
        }
    }

    /// The node, made here; an empty hidden view for nothing.
    pub fn place(&self) -> AnyElement {
        match &self.0 {
            Some(make) => {
                let mut els = untracked(|| make());
                if els.len() == 1 {
                    els.pop().expect("one element")
                } else {
                    let make = make.clone();
                    dynamic(move || untracked(|| make()))
                }
            }
            None => view().hidden().into_element(),
        }
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_some() {
            "Node"
        } else {
            "Node(null)"
        })
    }
}

/// A node held in data (agentui's `status?: React.ReactNode` in a session,
/// `icon?: React.ReactNode` in a file): text, which a TSX app gives as a
/// string, or a node a Rust app gives. JSX in a JS object has no Rust form, so a TSX app's
/// element there is left out (its default shows).
#[derive(Clone, Default, PartialEq, Debug)]
pub enum Content {
    /// Nothing (React's `undefined`, `null`).
    #[default]
    None,
    /// A text.
    Text(SharedString),
    /// A node, made where it is placed.
    Node(Node),
}

impl Content {
    /// Whether there is one (JS truthiness: an empty text is none).
    pub fn is_some(&self) -> bool {
        match self {
            Content::None => false,
            Content::Text(t) => !t.is_empty(),
            Content::Node(n) => n.is_some(),
        }
    }

    /// Its text (a node's is empty): where agentui shows nodes as text
    /// (a viewer's facts).
    pub fn text(&self) -> SharedString {
        match self {
            Content::Text(t) => t.clone(),
            _ => SharedString::default(),
        }
    }

    /// It, made here: a text, the node, or an empty hidden view.
    pub fn place(&self) -> AnyElement {
        match self {
            Content::Text(t) => text(t.clone()).into_element(),
            Content::Node(n) => n.place(),
            Content::None => view().hidden().into_element(),
        }
    }
}

impl From<&'static str> for Content {
    fn from(t: &'static str) -> Self {
        Content::Text(t.into())
    }
}

impl From<SharedString> for Content {
    fn from(t: SharedString) -> Self {
        Content::Text(t)
    }
}

impl From<Node> for Content {
    fn from(n: Node) -> Self {
        Content::Node(n)
    }
}

impl JsValue for Content {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | number".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.is_nullish() {
            return Ok(Content::None);
        }
        if let Some(s) = value.as_string() {
            return Ok(Content::Text(s.into()));
        }
        if let Some(n) = value.as_number() {
            return Ok(Content::Text(n.to_string().into()));
        }
        // An element (JSX) has no Rust form here: left out.
        Ok(Content::None)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Content::Text(t) => Ok(JsOwned::new(host, host.new_string(t.as_str())?)),
            _ => Ok(JsOwned::new(host, host.undefined())),
        }
    }
}

/// What a generated caller gives a component's slots as nodes
///: agentui's
/// `tools={onNew && <ViewerTool/>}`, by the slot's JS name. A [`Slot`] is
/// filled once, when the element is made, and a filled slot is given
/// whatever its content shows; a node here comes and goes with its
/// condition, and is made where the component places the slot, under the
/// contexts it provides there (React makes a prop's element where it is
/// placed). One pointer while there are none (`size_of::<Nodes>()` is a
/// `usize`'s).
///
/// TSX gives the slots themselves; its type there is `undefined`.
#[derive(Clone, Default)]
pub struct Nodes(Option<Rc<Vec<(&'static str, Node)>>>);

impl Nodes {
    /// The nodes given, by slot; `None` and empty nodes are not given.
    pub fn of<const N: usize>(given: [(&'static str, Option<Node>); N]) -> Self {
        let v: Vec<_> = given
            .into_iter()
            .filter_map(|(k, n)| n.filter(Node::is_some).map(|n| (k, n)))
            .collect();
        Self((!v.is_empty()).then(|| Rc::new(v)))
    }

    /// The node given to slot `name`, or none.
    pub fn get(&self, name: &str) -> Node {
        self.0
            .as_ref()
            .and_then(|v| v.iter().find(|(k, _)| *k == name))
            .map_or_else(Node::none, |(_, n)| n.clone())
    }

    /// Whether slot `name` is given a node.
    pub fn has(&self, name: &str) -> bool {
        self.0
            .as_ref()
            .is_some_and(|v| v.iter().any(|(k, _)| *k == name))
    }
}

impl PartialEq for Nodes {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b) || a == b,
            (None, None) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for Nodes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.0.iter().flat_map(|v| v.iter().map(|(k, _)| k)))
            .finish()
    }
}

impl JsValue for Nodes {
    fn ts_type(_types: &mut TsTypes) -> String {
        "undefined".into()
    }

    fn from_js(_value: JsIn<'_>) -> Result<Self, PropError> {
        Err(PropError(
            "nodes are given in Rust; TSX gives the slots".into(),
        ))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}

/// A node made while `when` holds: the same node each time it holds (a
/// condition that holds again shows it again, nothing else wakes).
pub fn shown<E: IntoElements>(
    when: impl Fn() -> bool + 'static,
    make: impl Fn() -> E + 'static,
) -> Memo<Option<Node>> {
    let node = Node::new(make);
    computed(move || when().then(|| node.clone()))
}

/// Whether a slot is given: the app's slot, or a node a Rust caller gave it.
pub fn given(slot: Prop<Option<Slot>>, nodes: Prop<Nodes>, name: &'static str) -> bool {
    slot.with(Option::is_some) || nodes.with(|n| n.has(name))
}

/// A slot placed: the app's slot, or the node a Rust caller gave it, coming
/// and going as it is given.
pub fn place(slot: Prop<Option<Slot>>, nodes: Prop<Nodes>, name: &'static str) -> AnyElement {
    let node = computed(move || nodes.with(|n| n.get(name)));
    dynamic(move || match slot.get() {
        Some(s) => vec![s.element().into_element()],
        None => node.with(Node::elements),
    })
}

/// A slot's element where one is given ([`place`]'s, for a slot with a
/// default the caller places otherwise).
pub fn take(
    slot: Prop<Option<Slot>>,
    nodes: Prop<Nodes>,
    name: &'static str,
) -> Option<AnyElement> {
    match slot.get() {
        Some(s) => Some(s.element().into_element()),
        None => {
            let n = nodes.with(|n| n.get(name));
            n.is_some().then(|| n.place())
        }
    }
}

/// What `make` makes, with what it provides (`provide_context`) seen by
/// those elements alone: React's provider around a subtree, where nsh's
/// contexts are otherwise a component's. `make` runs once, untracked.
pub fn scope<E: IntoElements + 'static>(make: impl Fn() -> E + 'static) -> AnyElement {
    when(true, make).into_element()
}

/// A closure providing contexts for a [`ScopeProvider`]'s subtree.
#[derive(Clone)]
struct Provide(Rc<dyn Fn()>);

impl PartialEq for Provide {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for Provide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Provide")
    }
}

impl JsValue for Provide {
    fn ts_type(_types: &mut TsTypes) -> String {
        "undefined".into()
    }

    fn from_js(_value: JsIn<'_>) -> Result<Self, PropError> {
        Err(PropError("a context provider is given in Rust".into()))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}

#[derive(Clone, PartialEq, Props)]
struct ScopeProviderProps {
    provide: Prop<Option<Provide>>,
    content: Prop<Option<Slot>>,
}

/// Transparent component host providing contexts to its `content` slot.
/// Because its root view styles none of its layout, nsh lays its single
/// child out through (`lay_out_through`), and because it is a real component
/// host above the placed slot content, JS/TSX elements placed in that slot
/// find this owner via `Core::owner_above`.
#[component]
fn ScopeProvider(props: ScopeProviderProps) -> impl IntoElement {
    if let Some(p) = props.provide.get_untracked() {
        (p.0)();
    }
    view().child(props.content.place(|e| e))
}

/// `children_each` passes the immediate child's host, including when the
/// child is a plain view. nsh-core =0.8.1 keeps ChildRef private and only
/// exposes is_text (element/builder.rs:3107-3135). Isolate the version-specific
/// Debug representation here until Child exposes its id. An unknown shape
/// fails closed, so a descendant never inherits a direct child's selector.
pub(crate) fn is_child_host(child: nsh_core::element::Child, host: nsh_core::NodeId) -> bool {
    !child.is_text() && format!("{child:?}") == format!("Child(Js({host}, false))")
}

/// Provides contexts (`provide`) to the subtree built by `make`, reaching
/// both Rust elements (including `slot_nodes`) and JS/TSX elements passed
/// through a caller's slot (`props.zoom`, etc.): `make()` runs directly inside
/// `ScopeProvider`'s `.content(...)` fill so any outer component slot and its
/// regions stay bound to the outer component's fill, while the placed element
/// sits under `ScopeProvider`'s component host so `Core::owner_above` gives
/// it the provided contexts.
pub fn provided<E: IntoElement + 'static>(
    provide: impl Fn() + 'static,
    make: impl FnOnce() -> E,
) -> AnyElement {
    scope_provider()
        .provide(Some(Provide(Rc::new(provide))))
        .content(make())
        .into_element()
}

/// Where a node made elsewhere is placed: React's `createPortal(node,
/// element)` into an element a component holds (`useState<HTMLElement>`
/// set by that element's `ref`). The holder places it ([`Target::place`]);
/// a maker fills it ([`Target::fill`]) until its owner goes.
#[derive(Clone, Copy, PartialEq)]
pub struct Target(Signal<Node>);

impl fmt::Debug for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Target")
    }
}

impl Target {
    /// An empty target, owned by the current component.
    pub fn new() -> Self {
        Self(signal(Node::none()))
    }

    /// What fills it, placed here (nothing while it is empty).
    pub fn place(self) -> AnyElement {
        dynamic(move || self.0.get().place())
    }

    /// Fills it with `node` until the current owner goes (a portal's
    /// lifetime is its maker's).
    pub fn fill(self, node: Node) {
        self.0.set(node);
        cleanup(move || self.0.set(Node::none()));
    }

    /// Whether something fills it (CSS's `:has(> *)` on its element).
    pub fn filled(self) -> bool {
        self.0.with(|n| n.is_some())
    }
}

impl Default for Target {
    fn default() -> Self {
        Self::new()
    }
}

/// A target is given in Rust (a viewer handing its bar of edits to the
/// kind's view inside it); its type in TSX is `undefined`.
impl JsValue for Target {
    fn ts_type(_types: &mut TsTypes) -> String {
        "undefined".into()
    }

    fn from_js(_value: JsIn<'_>) -> Result<Self, PropError> {
        Err(PropError("a target is given in Rust".into()))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Ok(JsOwned::new(host, host.undefined()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nodes_cost_one_pointer_while_absent_and_compare_by_node() {
        assert_eq!(std::mem::size_of::<Nodes>(), std::mem::size_of::<usize>());
        assert_eq!(Nodes::of([("tools", None)]), Nodes::default());
        let tools = Node::new(view);
        let a = Nodes::of([("tools", Some(tools.clone())), ("start", None)]);
        let b = Nodes::of([("tools", Some(tools.clone()))]);
        assert_eq!(a, b);
        assert!(a.has("tools") && !a.has("start"));
        assert_ne!(a, Nodes::of([("tools", Some(Node::new(view)))]));
    }
}
