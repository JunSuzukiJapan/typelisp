//! The checker's registry: what the program has defined
//! (`docs/dev/checker-rebuild-plan.md` 8).
//!
//! Definitions are keyed by their [`Path`], which already says which module
//! and which name. Every table keeps what each write replaced, so the writes
//! of a top-level form whose checking fails can be undone
//! ([`Registry::rollback`]) and those of one that succeeds kept
//! ([`Registry::commit`]).

use std::collections::HashMap;
use std::hash::Hash;
use std::rc::Rc;

use crate::typeck::defmacro::MacroShape;
use crate::check::lower::CoreForms;
use std::collections::BTreeMap;

use crate::types::{Path, Type, TypeParam};
use typelisp_mem::symbols::NsId;
use typelisp_mem::SymRef;

use super::generic::Base;
use super::tree::Typed;
use super::wire::{sorted, Ns, RegistryDelta, Sym};

/// Whether a data type is a sum of variants (`defenum`, `Option`, `Sexpr`
/// ...) or a struct of fields (`defstruct`, `Vector` ...). Only a struct is
/// built as a *mutable* boxed struct (`BoxedObj::Struct`); a sum's value is
/// an immutable enum box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AdtKind {
    Sum,
    Struct,
}

/// One variant of a sum type: its name and its fields' types, written in the
/// type's parameters. The name is the variant's member symbol
/// ([`typelisp_mem::symbols::member_symbol`]): a pattern finds it on the
/// type it matches by the name written, wherever it was written, as a method
/// call finds a method.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Variant {
    #[serde(with = "crate::owned_form::sym_serde")]
    pub name: SymRef,
    pub fields: Vec<Type>,
}

/// One `:where` bound: a trait a type parameter must implement, plus
/// (optionally) concrete pins for that trait's associated types — e.g.
/// `(Iter T (Item i32))` pins `T`'s `Item` to `i32`. `assoc` is empty for a
/// bound with no pins (`(Iter T)`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TraitBound {
    pub trait_path: Path,
    /// Associated-type name -> the type this bound pins it to. Only the pins
    /// the bound writes are here.
    pub assoc: BTreeMap<String, Type>,
}

/// One `&optional`/`&key` parameter of a function.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct OptKeyParam {
    /// The keyword a call passes it with (`:name`) — for an `&optional`
    /// parameter, which is passed by position, only what a message calls it.
    #[serde(with = "crate::owned_form::sym_serde")]
    pub name: SymRef,
    /// The declared type as written — always the plain (non-`Option`-
    /// wrapped) type, even when `default` is absent. See
    /// [`Self::effective_ty`] for the type bound in the callee's body and
    /// expected of an omitted call-site argument.
    pub decl_ty: Type,
    /// The checked default-value expression, when the parameter declared one
    /// (`(name type default-form)`), spliced into a call that omits the
    /// argument. `None` means "no default": the parameter's *effective* type
    /// is then `Option<decl_ty>` — a caller who does supply the argument
    /// still writes a plain `decl_ty`-typed value, wrapped into `Some` by the
    /// call.
    ///
    /// Held as an [`OwnedForm`](crate::owned_form::OwnedForm), not as the
    /// lowered core form itself: a `Value` is an index into *a* heap, and
    /// this signature outlives the checker's per-form root truncation and is
    /// written into a dump. Rebuilding it per call site with
    /// `owned_form::owned_to_value` is also the right splice semantics — each
    /// site needs its own cells, not a shared subtree. The source position
    /// survives the round trip because `OwnedForm::Cons` carries both of a
    /// cell's location slots.
    pub default: Option<crate::owned_form::OwnedForm>,
}

impl OptKeyParam {
    /// The type this parameter is bound at in the callee's body — see
    /// [`Self::default`]'s doc comment.
    pub fn effective_ty(&self) -> Type {
        opt_key_effective_ty(&self.decl_ty, self.default.is_some())
    }
}

/// [`OptKeyParam::effective_ty`] before the default has been checked into an
/// [`OwnedForm`](crate::owned_form::OwnedForm): all it depends on is
/// *whether* there is one.
pub(crate) fn opt_key_effective_ty(decl_ty: &Type, has_default: bool) -> Type {
    if has_default {
        decl_ty.clone()
    } else {
        Type::Named(Path::builtin(typelisp_mem::wk::OPTION), vec![decl_ty.clone()])
    }
}

/// A `defmacro`'s lambda list, as a call's arguments are counted against it
/// (every parameter and the result are `Sexpr`, so there is no type to
/// record).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct MacroDef {
    /// The number of leading required parameters — the call's minimum
    /// argument count.
    pub required: usize,
    /// The number of `&optional` parameters (each omittable, filled
    /// positionally after the required ones). Together with `required` this
    /// bounds a plain call's argument count when there is neither `&rest`
    /// nor `&key`.
    pub optional: usize,
    /// Whether the parameter list ends in `&rest name`.
    pub rest: bool,
    /// The `&key` parameter names (bare, no leading colon), empty when the
    /// lambda list has no `&key` section.
    pub keys: Vec<String>,
    /// Visible outside its defining module.
    pub public: bool,
    pub builtin: bool,
}

/// A `def-c-struct`: a struct laid out the way C lays it out, which exists
/// only behind a typed pointer (`Type::PtrTo`) into memory an `(unsafe ...)`
/// allocated. The layout is computed once, when the definition is checked,
/// by C's rules for the target's data model (`typelisp_mem::target::DataModel`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct CStructDef {
    /// The struct's fully-qualified name, its identity (`Type::CStruct`).
    pub name: Path,
    pub fields: Vec<CField>,
    /// `sizeof`, trailing padding included.
    pub size: u64,
    /// `_Alignof`.
    pub align: u64,
    /// Visible outside its defining module.
    pub public: bool,
}

/// One field of a [`CStructDef`].
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct CField {
    /// The field's member symbol: `p::x` finds it on the struct by the name
    /// written.
    #[serde(with = "crate::owned_form::sym_serde")]
    pub name: SymRef,
    /// A C scalar type, `ptr`, a `Type::PtrTo`, or a `Type::CStruct` held by
    /// value.
    pub ty: Type,
    /// `offsetof`.
    pub offset: u64,
}

/// A function: its type parameters, its parameter types and its result
/// type. The types may mention the type parameters.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct FnDef {
    pub type_params: Vec<TypeParam>,
    pub params: Vec<Type>,
    pub ret: Type,
    pub public: bool,
    /// Implemented in Rust, with no typelisp body.
    pub builtin: bool,
    /// A C function (`defffi`).
    pub ffi: bool,
    /// The element type of a trailing `&rest` parameter.
    pub rest: Option<Type>,
    pub optionals: Vec<OptKeyParam>,
    pub keys: Vec<OptKeyParam>,
    /// The `:where` bounds, by the type parameter they bound.
    pub bounds: Vec<(TypeParam, Vec<TraitBound>)>,
}

impl FnDef {
    /// A function the program defined with required parameters only.
    pub(crate) fn plain(type_params: Vec<TypeParam>, params: Vec<Type>, ret: Type) -> FnDef {
        FnDef {
            type_params,
            params,
            ret,
            public: false,
            builtin: false,
            ffi: false,
            rest: None,
            optionals: Vec::new(),
            keys: Vec::new(),
            bounds: Vec::new(),
        }
    }
}

/// A method of a type. Its type parameters are the type's, in order, then
/// the method's own (`docs/dev/checker-rebuild-plan.md` 7.3).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct MethodDef {
    pub sig: FnDef,
    /// The first parameter is the receiver.
    pub instance: bool,
    /// The module a `defmethod` outside an `impl` was written in, where a
    /// method without `pub` is visible; `None` for one an `impl` gave.
    pub home: Option<Path>,
    /// For a method written for one instantiation of a generic type, that
    /// instantiation's type arguments: its code is named for them.
    pub inst_args: Option<Vec<Type>>,
}

/// A type: its kind, its type parameters, and a struct's fields or a sum
/// type's variants.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TypeDef {
    pub kind: AdtKind,
    pub params: Vec<TypeParam>,
    pub public: bool,
    /// Implemented in Rust (`Vector`, `HashTable`, ...): no `make-instance`.
    pub builtin: bool,
    /// Defined by the standard library, so only the standard library may
    /// write an inherent `impl` of it.
    pub stdlib: bool,
    /// A struct's fields, in order. Their types are written in this type's
    /// own parameters.
    pub fields: Vec<Field>,
    /// A sum type's variants, in order: a variant is its index here. Their
    /// field types are written in this type's own parameters.
    pub variants: Vec<Variant>,
}

impl TypeDef {
    /// The index of the variant `name` (a member symbol), if it is one.
    pub(crate) fn variant_index(&self, name: SymRef) -> Option<usize> {
        self.variants.iter().position(|v| v.name == name)
    }
}

/// A struct's field: its member symbol, its type, whether it is `pub`, and
/// whether it has a default.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Field {
    #[serde(with = "crate::owned_form::sym_serde")]
    pub name: SymRef,
    pub ty: Type,
    pub public: bool,
    /// Written with a default, which `make-instance` gives the slot when
    /// it is not given ([`super::defstruct::default_method`]).
    pub default: bool,
}

/// What a module-level name in the type name space is: a type, a type
/// alias, a trait or a C struct, never two of them.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) enum TypeEntry {
    Type(TypeDef),
    /// A `deftype`: the type `body` stands for, written in its `params`.
    Alias { public: bool, params: Vec<TypeParam>, body: Type },
    Trait(TraitDef),
    /// A `def-c-struct`: its fields laid out as C lays them out.
    CStruct(CStructDef),
}

/// A trait: its type parameters, `Self` first and then its associated
/// types (`docs/dev/checker-rebuild-plan.md` 7.4), and its own methods'
/// signatures, written in them.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct TraitDef {
    pub(crate) params: Vec<TypeParam>,
    /// The trait's own methods, in the order the `deftrait` wrote them. A
    /// method's type parameters are the trait's.
    #[serde(with = "super::wire::sym_pairs")]
    pub(crate) methods: Vec<(SymRef, FnDef)>,
    /// The methods the `deftrait` gave a body, which an `impl` may leave out.
    #[serde(with = "super::wire::syms")]
    pub(crate) defaults: Vec<SymRef>,
    /// The methods written without a `self` receiver: static ones, called
    /// through a type (`(Type::name ...)`, or `(T::name ...)` on a type
    /// parameter the trait bounds) rather than on a value.
    #[serde(with = "super::wire::syms")]
    pub(crate) statics: Vec<SymRef>,
    /// The traits a type implementing this one implements too, written in
    /// this one's parameters.
    pub(crate) supertraits: Vec<TraitBound>,
    pub(crate) public: bool,
}

impl TraitDef {
    /// The signature of the trait's own method `name`.
    pub(crate) fn method(&self, name: SymRef) -> Option<&FnDef> {
        self.methods.iter().find(|(n, _)| *n == name).map(|(_, d)| d)
    }

    /// Whether the trait's own method `name` has no `self` receiver.
    pub(crate) fn is_static(&self, name: SymRef) -> bool {
        self.statics.contains(&name)
    }
}

/// The owner of the methods every type has (`(defmethod f<T> ((x T)) ...)`),
/// which no program can name: a leading space is unwritable in source.
pub(crate) fn every_type_owner() -> Path {
    Path::in_ns(NsId::STD, " every type")
}

/// A blanket `impl`, `(impl<T> Trait T ...)`: the owner its methods are
/// defined under, which no program can name; its type parameter; the
/// bounds a type meets to be covered; and the associated types it binds, by
/// name. The bounds and the associated types are written in the parameter.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct BlanketImpl {
    pub(crate) owner: Path,
    pub(crate) param: TypeParam,
    pub(crate) bounds: Vec<TraitBound>,
    pub(crate) assoc: BTreeMap<String, Type>,
}

impl BlanketImpl {
    /// The associated type `name` it binds for the type `ty` it covers.
    pub(crate) fn assoc_at(&self, name: &str, ty: &Type) -> Option<Type> {
        let at = super::subst::Subst::positional(&[self.param], std::slice::from_ref(ty));
        self.assoc.get(name).map(|t| at.apply(t))
    }
}

/// An `impl` of a trait for a type: for every instantiation of it, or for
/// the one `args` names. The associated types it binds, by name, and the
/// bounds its `(:where ...)` puts on the type's parameters are written in
/// the type's parameters.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct TraitImpl {
    pub(crate) args: Option<Vec<Type>>,
    pub(crate) assoc: BTreeMap<String, Type>,
    pub(crate) bounds: Vec<(TypeParam, Vec<TraitBound>)>,
}

/// What a module-level name in the value name space is: one of four, never
/// two of them (`docs/dev/name-resolution.md` 1). Of a macro, whether it is
/// `pub` and how many arguments a call of it may have; its body is the
/// evaluator's, which expands it. A symbol macro's expansion is the
/// evaluator's too, held as the body of a macro of no arguments at its path.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) enum ValueDef {
    Fn(FnDef),
    Var(VarDef),
    Macro { public: bool, shape: MacroShape },
    SymbolMacro { public: bool },
}

impl ValueDef {
    /// Whether it is visible outside its module.
    pub(crate) fn public(&self) -> bool {
        match self {
            ValueDef::Fn(def) => def.public,
            ValueDef::Var(def) => def.public,
            ValueDef::Macro { public, .. } | ValueDef::SymbolMacro { public } => *public,
        }
    }
}

/// A global variable: its type, and whether it is `pub`.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct VarDef {
    pub(crate) ty: Type,
    pub(crate) public: bool,
    /// Whether `setf` may assign it: not a `defconstant`.
    pub(crate) mutable: bool,
}

/// A generic function's or method's checked body, kept to be specialized:
/// its parameters' names and types (a method's receiver first), its result
/// type, and the body, every type in them settled except for the
/// definition's own type parameters; and the module the body was written
/// in, which is what it sees from.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Template {
    #[serde(with = "super::wire::sym_pairs")]
    pub(crate) params: Vec<(SymRef, Type)>,
    pub(crate) ret: Type,
    pub(crate) body: Vec<Typed>,
    pub(crate) here: super::wire::Ns,
}

/// Which writes a question about the registry's keys is about.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Since {
    /// Those since the last commit.
    Commit,
    /// Every one: what the registry holds.
    Ever,
}

/// What changed in one table: each key written, with what it holds now
/// (`None`: removed).
pub(crate) type Changes<K, V> = Vec<(K, Option<V>)>;

/// One table of the registry, keeping what each write replaced since the
/// last commit.
#[derive(Debug)]
pub(crate) struct Table<K, V> {
    map: HashMap<K, V>,
    undo: Vec<(K, Option<V>)>,
    /// The generation each key was last written at, removed ones included:
    /// what a dump's unit asks for ([`Self::changed_since`]).
    stamps: HashMap<K, u64>,
    /// The generation of the writes being made: the number of commits.
    generation: u64,
}

impl<K, V> Default for Table<K, V> {
    fn default() -> Self {
        Table { map: HashMap::new(), undo: Vec::new(), stamps: HashMap::new(), generation: 0 }
    }
}

impl<K: Hash + Eq + Clone, V> Table<K, V> {
    pub(crate) fn get(&self, k: &K) -> Option<&V> {
        self.map.get(k)
    }

    pub(crate) fn insert(&mut self, k: K, v: V) {
        self.stamps.insert(k.clone(), self.generation);
        let replaced = self.map.insert(k.clone(), v);
        self.undo.push((k, replaced));
    }

    pub(crate) fn remove(&mut self, k: &K) {
        self.stamps.insert(k.clone(), self.generation);
        let replaced = self.map.remove(k);
        self.undo.push((k.clone(), replaced));
    }

    /// Write what a dump's unit says `k` holds: `None` is removed.
    pub(crate) fn put(&mut self, k: K, v: Option<V>) {
        match v {
            Some(v) => self.insert(k, v),
            None => self.remove(&k),
        }
    }

    /// Every key written at the generation `since` or later, with what it
    /// holds now (`None`: removed). A write a rollback undid is among them,
    /// with what the key held before it, which writing again changes nothing.
    pub(crate) fn changed_since(&self, since: u64) -> Changes<K, V>
    where
        V: Clone,
    {
        self.stamps.iter().filter(|(_, g)| **g >= since).map(|(k, _)| (k.clone(), self.map.get(k).cloned())).collect()
    }

    /// Every key and value.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.map.iter()
    }

    /// The keys written since the last commit, each once for each write.
    pub(crate) fn written(&self) -> impl Iterator<Item = &K> {
        self.undo.iter().map(|(k, _)| k)
    }

    /// The keys written since `since`: since the last commit, or ever (every
    /// key the table holds).
    pub(crate) fn keys(&self, since: Since) -> Vec<K> {
        match since {
            Since::Commit => self.written().cloned().collect(),
            Since::Ever => self.map.keys().cloned().collect(),
        }
    }

    fn commit(&mut self, generation: u64) {
        self.undo.clear();
        self.generation = generation;
    }

    fn rollback(&mut self) {
        while let Some((k, replaced)) = self.undo.pop() {
            match replaced {
                Some(v) => {
                    self.map.insert(k, v);
                }
                None => {
                    self.map.remove(&k);
                }
            }
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct Registry {
    /// Functions, global variables and macros: one name space.
    pub(crate) values: Table<Path, ValueDef>,
    pub(crate) types: Table<Path, TypeEntry>,
    /// Methods, by the type and the method's member symbol.
    methods: Table<(Path, SymRef), MethodDef>,
    /// Methods written for one instantiation of a generic type, by the type,
    /// the member symbol and the instantiation's type arguments.
    inst_methods: Table<(Path, SymRef), Vec<(Vec<Type>, MethodDef)>>,
    /// The name of every instance method a type has and of every trait's
    /// method: what a call's first argument may be the receiver of.
    method_names: Table<SymRef, ()>,
    /// What a `use` brought into a module: the module and the name it is
    /// brought in under, and the definition.
    pub(crate) imports: Table<(NsId, SymRef), Path>,
    /// The imports a `pub use` brought in, which a path through the module
    /// reaches.
    pub(crate) reexports: Table<(NsId, SymRef), ()>,
    /// The variants a `use` of a type brought in bare: the type and the
    /// variant's index.
    pub(crate) ctors: Table<(NsId, SymRef), (Path, usize)>,
    /// The static methods a `use` of a type brought in bare: the type and the
    /// method's member symbol.
    pub(crate) static_uses: Table<(NsId, SymRef), (Path, SymRef)>,
    /// The modules a `use` brought in under a short name (`(use std::math)`
    /// makes `math` one).
    pub(crate) module_aliases: Table<(NsId, SymRef), NsId>,
    /// The modules a `module` or an `in-module` made, for a path to step
    /// into.
    pub(crate) modules: Table<NsId, ()>,
    templates: Table<Base, Rc<Template>>,
    /// The `impl`s of a trait for a type, by the trait and the type.
    pub(crate) trait_impls: Table<(Path, Path), Vec<TraitImpl>>,
    /// The blanket `impl` (one for a type variable) of each trait that has
    /// one.
    pub(crate) blanket_impls: Table<Path, BlanketImpl>,
    /// The trait whose blanket `impl`'s methods each owner holds.
    blanket_owners: Table<Path, Path>,
    /// The methods an `impl` left out and took from the trait's default
    /// body, by the type and the member symbol: the trait, and its
    /// parameters there, written in the method's type parameters.
    defaulted: Table<(Path, SymRef), (Path, Vec<Type>)>,
    /// The documentation strings definitions wrote.
    pub(crate) docs: Table<Definition, String>,
    /// Where each definition written in a source was written: its form.
    pub(crate) locs: Table<Definition, crate::Loc>,
    /// The functions a `defsignature` declared whose `defun` has not come
    /// yet.
    pub(crate) predeclared: Table<Path, ()>,
    /// The functions lifted for C callbacks so far, to name the next one.
    callbacks_lifted: std::cell::Cell<u64>,
    /// The macros `macrolet` has bound so far, to name the next one.
    local_macros: std::cell::Cell<u64>,
    /// The number of commits: the generation of the writes being made.
    generation: u64,
    /// At the REPL, what `:*`, `:**` and `:***` read: each keyword and the
    /// global holding the result it stands for, `None` before there are
    /// that many results ([`Self::prompt_result`]). Empty anywhere else.
    pub(crate) prompt_results: Vec<(SymRef, Option<Path>)>,
    /// The results a form has read through one of those keywords, which
    /// stay defined however old they get: a definition may still read them.
    pub(crate) prompt_results_read: std::cell::RefCell<std::collections::HashSet<Path>>,
    /// How many result globals the REPL has defined, to name the next one.
    pub(crate) prompt_results_made: u64,
}

/// A definition, as its documentation string and its place are kept by:
/// a function, a macro, a
/// global variable, a type or a trait by its path, a type's method or a
/// trait's own method by the type or the trait and the member symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub(crate) enum Definition {
    Fn(Path),
    Macro(Path),
    Var(Path),
    Type(Path),
    Trait(Path),
    Method(Path, #[serde(with = "crate::owned_form::sym_serde")] SymRef),
    TraitMethod(Path, #[serde(with = "crate::owned_form::sym_serde")] SymRef),
}

impl Registry {
    /// The global the keyword `sym` reads at the REPL (`:*` and the like),
    /// and its type, noting that it was read. `None` for any other symbol,
    /// and anywhere but at the REPL.
    pub(crate) fn prompt_result(&self, sym: SymRef) -> Option<Result<(Path, Type), crate::Error>> {
        let (_, path) = self.prompt_results.iter().find(|(k, _)| *k == sym)?;
        let Some(path) = path else {
            return Some(Err(crate::Error::TypeError(format!("`{}` has no value yet: there have not been that many results", sym.spelling()))));
        };
        let Some(ValueDef::Var(var)) = self.values.get(path) else {
            unreachable!("a prompt result is a global the REPL defined")
        };
        self.prompt_results_read.borrow_mut().insert(*path);
        Some(Ok((*path, var.ty.clone())))
    }

    pub(crate) fn type_def(&self, path: &Path) -> Option<&TypeDef> {
        match self.types.get(path) {
            Some(TypeEntry::Type(def)) => Some(def),
            _ => None,
        }
    }

    pub(crate) fn fn_def(&self, path: &Path) -> Option<&FnDef> {
        match self.values.get(path) {
            Some(ValueDef::Fn(def)) => Some(def),
            _ => None,
        }
    }

    /// Define (or redefine) the function `path`. Seen at once, so a body can
    /// call the function it belongs to.
    pub(crate) fn define_fn(&mut self, path: Path, def: FnDef) {
        self.values.insert(path, ValueDef::Fn(def));
    }

    /// The generic function's or method's body, to specialize.
    pub(crate) fn template(&self, base: &Base) -> Option<Rc<Template>> {
        self.templates.get(base).cloned()
    }

    /// Keep the generic function's or method's body, or forget the one an
    /// earlier definition kept (`None`: it is not generic now).
    pub(crate) fn set_template(&mut self, base: Base, template: Option<Template>) {
        match template {
            Some(t) => self.templates.insert(base, Rc::new(t)),
            None => self.templates.remove(&base),
        }
    }

    /// A number no macro `macrolet` bound has had.
    pub(crate) fn next_local_macro(&self) -> u64 {
        let n = self.local_macros.get();
        self.local_macros.set(n + 1);
        n
    }

    /// A number no lifted callback's name has had.
    pub(crate) fn next_callback(&self) -> u64 {
        let n = self.callbacks_lifted.get();
        self.callbacks_lifted.set(n + 1);
        n
    }

    /// Write the generic body a dump's unit says `base` has (`None`: none).
    pub(crate) fn put_template(&mut self, base: Base, template: Option<Rc<Template>>) {
        self.templates.put(base, template);
    }

    /// Write the method a dump's unit says an `impl` took from its trait's
    /// default body (`None`: none).
    pub(crate) fn put_defaulted(&mut self, key: (Path, SymRef), defaulted: Option<(Path, Vec<Type>)>) {
        self.defaulted.put(key, defaulted);
    }

    /// The method `name` of the type `owner` written for every instantiation.
    pub(crate) fn method(&self, owner: &Path, name: SymRef) -> Option<&MethodDef> {
        self.methods.get(&(*owner, name))
    }

    /// The methods of the type `owner`: those for every instantiation, then
    /// those written for one, each by its member symbol.
    pub(crate) fn methods_of(&self, owner: Path) -> impl Iterator<Item = (SymRef, &MethodDef)> {
        let every = self.methods.iter().filter(move |((o, _), _)| *o == owner).map(|((_, n), m)| (*n, m));
        let one = self.inst_methods.iter().filter(move |((o, _), _)| *o == owner).flat_map(|((_, n), insts)| insts.iter().map(move |(_, m)| (*n, m)));
        every.chain(one)
    }

    /// The method of `owner` whose code is named `code`: the method of that
    /// name for every instantiation, or the one written for an
    /// instantiation whose code has that name.
    pub(crate) fn method_by_code(&self, owner: &Path, code: SymRef) -> Option<&MethodDef> {
        self.method(owner, code).or_else(|| {
            self.inst_methods
                .iter()
                .filter(|((o, _), _)| o == owner)
                .flat_map(|((_, n), insts)| insts.iter().map(move |(args, m)| (*n, args, m)))
                .find(|(n, args, _)| super::generic::method_specialization(owner, *n, args) == code)
                .map(|(_, _, m)| m)
        })
    }

    /// Whether `owner` has a method `name` written for one instantiation.
    pub(crate) fn has_inst_method(&self, owner: &Path, name: SymRef) -> bool {
        self.inst_methods.get(&(*owner, name)).is_some()
    }

    /// The methods `name` of `owner` written for one instantiation each,
    /// with the instantiations' type arguments.
    pub(crate) fn inst_methods(&self, owner: &Path, name: SymRef) -> &[(Vec<Type>, MethodDef)] {
        self.inst_methods.get(&(*owner, name)).map_or(&[], Vec::as_slice)
    }

    /// Define the blanket `impl` `def` of the trait `trait_path`.
    pub(crate) fn define_blanket(&mut self, trait_path: Path, def: BlanketImpl) {
        self.blanket_owners.insert(def.owner, trait_path);
        self.blanket_impls.insert(trait_path, def);
    }

    /// The trait whose blanket `impl`'s methods `owner` holds, when it is
    /// such an owner.
    pub(crate) fn blanket_trait(&self, owner: &Path) -> Option<Path> {
        self.blanket_owners.get(owner).copied()
    }

    /// The blanket `impl` of the trait `trait_path`, when it has one: a
    /// trait has at most one.
    pub(crate) fn blanket_of(&self, trait_path: &Path) -> Option<&BlanketImpl> {
        self.blanket_impls.get(trait_path)
    }

    /// The blanket `impl`s that have a method named `name`, with their
    /// traits.
    pub(crate) fn blankets_with_method(&self, name: SymRef) -> Vec<(Path, &BlanketImpl)> {
        self.blanket_impls.iter().filter(|(_, b)| self.method(&b.owner, name).is_some()).map(|(t, b)| (*t, b)).collect()
    }

    /// Define (or redefine) the trait `path`.
    pub(crate) fn define_trait(&mut self, path: Path, def: TraitDef) {
        for (name, _) in &def.methods {
            self.method_names.insert(*name, ());
        }
        self.types.insert(path, TypeEntry::Trait(def));
    }

    /// Whether some type has an instance method `name`, or some trait a
    /// method `name`: whether a call of `name` may be a method call.
    pub(crate) fn is_method_name(&self, name: SymRef) -> bool {
        self.method_names.get(&name).is_some()
    }

    /// The method `name` every type has: a `defmethod` whose receiver's type
    /// is one of its own type parameters. A type's own method of that name
    /// is looked up first ([`super::expr::Cx::receiver_method`]).
    pub(crate) fn every_type_method(&self, name: SymRef) -> Option<&MethodDef> {
        self.method(&every_type_owner(), name).filter(|m| m.instance)
    }

    /// Define (or redefine) the method `name` of `owner`.
    pub(crate) fn define_method(&mut self, owner: Path, name: SymRef, def: MethodDef) {
        if self.defaulted.get(&(owner, name)).is_some() {
            self.defaulted.remove(&(owner, name));
        }
        if def.instance {
            self.method_names.insert(name, ());
        }
        self.methods.insert((owner, name), def);
    }

    /// Define the method `name` of `owner` as the default body of the trait
    /// `trait_path`, whose parameters are `at` there.
    pub(crate) fn define_defaulted_method(&mut self, owner: Path, name: SymRef, def: MethodDef, trait_path: Path, at: Vec<Type>) {
        self.define_method(owner, name, def);
        self.defaulted.insert((owner, name), (trait_path, at));
    }

    /// The trait whose default body the method `name` of `owner` is, and the
    /// trait's parameters there.
    pub(crate) fn defaulted(&self, owner: &Path, name: SymRef) -> Option<&(Path, Vec<Type>)> {
        self.defaulted.get(&(*owner, name))
    }

    /// Define (or redefine) the method `name` of `owner` for the
    /// instantiation `args`.
    pub(crate) fn define_inst_method(&mut self, owner: Path, name: SymRef, args: Vec<Type>, def: MethodDef) {
        if def.instance {
            self.method_names.insert(name, ());
        }
        let mut insts = self.inst_methods.get(&(owner, name)).cloned().unwrap_or_default();
        insts.retain(|(a, _)| *a != args);
        insts.push((args, def));
        self.inst_methods.insert((owner, name), insts);
    }

    /// Every type with an instance method `name`, written as a message names
    /// it: the type itself for a method of every instantiation, the
    /// instantiation for one of one. Sorted, so a message is the same from
    /// run to run.
    pub(crate) fn types_with_instance_method(&self, name: SymRef) -> Vec<String> {
        let view = typelisp_print::shared::name_view();
        let mut out: Vec<String> = self
            .methods
            .iter()
            .filter(|((owner, m), def)| *m == name && def.instance && self.blanket_owners.get(owner).is_none() && *owner != every_type_owner())
            .map(|((owner, _), _)| view.definition(owner.ns(), owner.name_symbol()))
            .collect();
        for ((owner, m), insts) in self.inst_methods.iter() {
            if *m == name {
                out.extend(insts.iter().filter(|(_, def)| def.instance).map(|(args, _)| Type::Named(*owner, args.clone()).to_string()));
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// The methods (each for every instantiation, or for one) defined since
    /// `since`, by their types and member symbols.
    pub(crate) fn method_keys(&self, since: Since) -> Vec<(Path, SymRef)> {
        let mut keys = self.methods.keys(since);
        keys.extend(self.inst_methods.keys(since));
        keys
    }

    /// The method `name` of the type `owner` for a value whose type arguments
    /// are `args`: the instantiation's own, or the one for every
    /// instantiation.
    pub(crate) fn method_at(&self, owner: &Path, name: SymRef, args: &[Type]) -> Option<&MethodDef> {
        let key = (*owner, name);
        let own = self.inst_methods.get(&key).and_then(|insts| insts.iter().find(|(a, _)| a == args)).map(|(_, m)| m);
        own.or_else(|| self.methods.get(&key))
    }

    /// Keep every write since the last commit.
    pub(crate) fn commit(&mut self) {
        self.generation += 1;
        let g = self.generation;
        self.values.commit(g);
        self.types.commit(g);
        self.methods.commit(g);
        self.inst_methods.commit(g);
        self.method_names.commit(g);
        self.imports.commit(g);
        self.reexports.commit(g);
        self.ctors.commit(g);
        self.static_uses.commit(g);
        self.module_aliases.commit(g);
        self.modules.commit(g);
        self.templates.commit(g);
        self.trait_impls.commit(g);
        self.blanket_impls.commit(g);
        self.blanket_owners.commit(g);
        self.defaulted.commit(g);
        self.docs.commit(g);
        self.locs.commit(g);
        self.predeclared.commit(g);
    }

    /// The generation of the writes being made: what a dump's unit is
    /// taken since ([`Self::changed_since`]).
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// Every entry written at the generation `since` or later, but the
    /// generic bodies ([`super::wire::RebuiltBodies`]) and the places
    /// definitions were written, which only the language server reads.
    pub(crate) fn changed_since(&self, since: u64) -> RegistryDelta {
        let sym = |s: SymRef| Sym(s);
        let ns_sym = |(n, s): (NsId, SymRef)| (Ns(n), Sym(s));
        RegistryDelta {
            values: sorted(self.values.changed_since(since)),
            types: sorted(self.types.changed_since(since)),
            methods: sorted(self.methods.changed_since(since).into_iter().map(|((p, m), v)| ((p, sym(m)), v)).collect()),
            inst_methods: sorted(self.inst_methods.changed_since(since).into_iter().map(|((p, m), v)| ((p, sym(m)), v)).collect()),
            method_names: sorted(self.method_names.changed_since(since).into_iter().map(|(m, v)| (sym(m), v)).collect()),
            imports: sorted(self.imports.changed_since(since).into_iter().map(|(k, v)| (ns_sym(k), v)).collect()),
            reexports: sorted(self.reexports.changed_since(since).into_iter().map(|(k, v)| (ns_sym(k), v)).collect()),
            ctors: sorted(self.ctors.changed_since(since).into_iter().map(|(k, v)| (ns_sym(k), v)).collect()),
            static_uses: sorted(self.static_uses.changed_since(since).into_iter().map(|(k, v)| (ns_sym(k), v.map(|(p, m)| (p, sym(m))))).collect()),
            module_aliases: sorted(self.module_aliases.changed_since(since).into_iter().map(|(k, v)| (ns_sym(k), v.map(Ns))).collect()),
            modules: sorted(self.modules.changed_since(since).into_iter().map(|(k, v)| (Ns(k), v)).collect()),
            trait_impls: sorted(self.trait_impls.changed_since(since)),
            blanket_impls: sorted(self.blanket_impls.changed_since(since)),
            blanket_owners: sorted(self.blanket_owners.changed_since(since)),
            docs: sorted(self.docs.changed_since(since)),
            predeclared: sorted(self.predeclared.changed_since(since)),
            callbacks_lifted: self.callbacks_lifted.get(),
            local_macros: self.local_macros.get(),
        }
    }

    /// Write what a dump's unit says changed, uncommitted.
    pub(crate) fn apply(&mut self, d: RegistryDelta) {
        d.values.into_iter().for_each(|(k, v)| self.values.put(k, v));
        d.types.into_iter().for_each(|(k, v)| self.types.put(k, v));
        d.methods.into_iter().for_each(|((p, m), v)| self.methods.put((p, m.0), v));
        d.inst_methods.into_iter().for_each(|((p, m), v)| self.inst_methods.put((p, m.0), v));
        d.method_names.into_iter().for_each(|(m, v)| self.method_names.put(m.0, v));
        d.imports.into_iter().for_each(|((n, s), v)| self.imports.put((n.0, s.0), v));
        d.reexports.into_iter().for_each(|((n, s), v)| self.reexports.put((n.0, s.0), v));
        d.ctors.into_iter().for_each(|((n, s), v)| self.ctors.put((n.0, s.0), v));
        d.static_uses.into_iter().for_each(|((n, s), v)| self.static_uses.put((n.0, s.0), v.map(|(p, m)| (p, m.0))));
        d.module_aliases.into_iter().for_each(|((n, s), v)| self.module_aliases.put((n.0, s.0), v.map(|m| m.0)));
        d.modules.into_iter().for_each(|(n, v)| self.modules.put(n.0, v));
        d.trait_impls.into_iter().for_each(|(k, v)| self.trait_impls.put(k, v));
        d.blanket_impls.into_iter().for_each(|(k, v)| self.blanket_impls.put(k, v));
        d.blanket_owners.into_iter().for_each(|(k, v)| self.blanket_owners.put(k, v));
        d.docs.into_iter().for_each(|(k, v)| self.docs.put(k, v));
        d.predeclared.into_iter().for_each(|(k, v)| self.predeclared.put(k, v));
        // A name a later unit gives is none an earlier one gave.
        self.callbacks_lifted.set(self.callbacks_lifted.get().max(d.callbacks_lifted));
        self.local_macros.set(self.local_macros.get().max(d.local_macros));
    }

    /// The generic bodies written at the generation `since` or later
    /// (`None`: forgotten).
    pub(crate) fn templates_since(&self, since: u64) -> Changes<Base, Rc<Template>> {
        self.templates.changed_since(since)
    }

    /// The methods an `impl` took from its trait's default body, recorded
    /// or forgotten at the generation `since` or later.
    pub(crate) fn defaulted_since(&self, since: u64) -> Changes<(Path, SymRef), (Path, Vec<Type>)> {
        self.defaulted.changed_since(since)
    }

    /// Undo every write since the last commit.
    pub(crate) fn rollback(&mut self) {
        self.values.rollback();
        self.types.rollback();
        self.methods.rollback();
        self.inst_methods.rollback();
        self.method_names.rollback();
        self.imports.rollback();
        self.reexports.rollback();
        self.ctors.rollback();
        self.static_uses.rollback();
        self.module_aliases.rollback();
        self.modules.rollback();
        self.templates.rollback();
        self.trait_impls.rollback();
        self.blanket_impls.rollback();
        self.blanket_owners.rollback();
        self.defaulted.rollback();
        self.docs.rollback();
        self.locs.rollback();
        self.predeclared.rollback();
    }
}

/// What building core IR asks of the types this registry knows.
impl CoreForms for Registry {
    fn type_kind(&self, p: &Path) -> Option<AdtKind> {
        self.type_def(p).map(|d| d.kind)
    }

    fn builtin_fn_sig(&self, p: &Path) -> Option<(Vec<Type>, Type)> {
        self.fn_def(p).filter(|d| d.builtin && !d.ffi).map(|d| (d.params.clone(), d.ret.clone()))
    }

    fn builtin_method_sig(&self, owner: &Path, method: SymRef) -> Option<(Vec<Type>, Type)> {
        self.methods.get(&(*owner, method)).filter(|m| m.sig.builtin).map(|m| (m.sig.params.clone(), m.sig.ret.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(name: &str) -> Path {
        Path::in_ns(NsId::ROOT, name)
    }

    fn def(ret: Type) -> FnDef {
        FnDef::plain(Vec::new(), Vec::new(), ret)
    }

    #[test]
    fn a_rollback_removes_what_was_defined() {
        let mut r = Registry::default();
        r.define_fn(f("a"), def(Type::Int));
        r.rollback();
        assert!(r.fn_def(&f("a")).is_none());
    }

    #[test]
    fn a_rollback_restores_what_was_redefined() {
        let mut r = Registry::default();
        r.define_fn(f("a"), def(Type::Int));
        r.commit();
        r.define_fn(f("a"), def(Type::Bool));
        r.define_fn(f("a"), def(Type::Str));
        r.rollback();
        assert_eq!(r.fn_def(&f("a")).map(|d| &d.ret), Some(&Type::Int));
    }

    #[test]
    fn a_commit_keeps_what_was_written() {
        let mut r = Registry::default();
        r.define_fn(f("a"), def(Type::Int));
        r.commit();
        r.rollback();
        assert_eq!(r.fn_def(&f("a")).map(|d| &d.ret), Some(&Type::Int));
    }
}
