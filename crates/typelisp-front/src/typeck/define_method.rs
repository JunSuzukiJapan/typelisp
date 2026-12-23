//! Defining a method an `impl` gives a type: what the inherent `impl`
//! ([`super::impl_block`]) and a trait's ([`super::trait_impl`]) share.

use crate::check::lower::CoreForms;
use crate::typeck::registry::TraitBound;
use crate::types::{is_type_application, prim_type_path, scalar_of_symbol, Path, Type, TypeParam};
use crate::{Error, Heap, Loc, Value};
use typelisp_mem::symbols::NsId;
use typelisp_mem::SymRef;

use super::defun::{by_param, lower_all};
use super::lambda_list::{bindings, LambdaList};
use super::expr::Cx;
use super::generic::{method_specialization, Base, Requests};
use super::block::check_named_body;
use super::locals::Locals;
use super::lower::Lowering;
use super::define::Definer;
use super::registry::{FnDef, MethodDef, Registry, Template, TypeEntry};
use super::resolve::find_named;
use super::scope::TypeScope;
use super::subst::Subst;

/// A method about to be defined: whose it is, its parameters (the receiver
/// first, for an instance method) and its result type.
pub(crate) struct Method {
    pub(crate) owner: Path,
    pub(crate) method: SymRef,
    /// Its name as written, which names its block.
    pub(crate) name: SymRef,
    pub(crate) instance: bool,
    pub(crate) public: bool,
    pub(crate) params: LambdaList,
    pub(crate) ret: Type,
    /// The `:where` bounds on its type parameters.
    pub(crate) bounds: Vec<(TypeParam, TraitBound)>,
    /// The instantiation of `owner` it is written for, when its `impl` is
    /// for one.
    pub(crate) inst: Option<Vec<Type>>,
}

/// Register `def` with the type parameters `scope` declares, check `body`,
/// and return the method's code, rooted — or `None` when it is generic and
/// kept to be specialized where it is called. `self_type` is what `Self`
/// stands for in the body.
///
/// The method is registered before its body is checked, so the body can
/// call it. The caller undoes the definition if checking fails.
#[allow(clippy::too_many_arguments)]
pub(crate) fn define_method(
    reg: &mut Registry,
    d: &mut Definer,
    heap: &mut Heap,
    requests: &mut Requests,
    scope: &TypeScope,
    self_type: Option<&Type>,
    def: Method,
    body: &[(Value, Option<Loc>)],
) -> Result<Option<Value>, Error> {
    let Method { owner, method, name, instance, public, params: list, ret, bounds, inst } = def;
    let bounded = scope.bound(bounds.clone());
    let type_params = scope.params().to_vec();
    let LambdaList { required, optionals, rest, keys, bound: params, locs } = list;
    let sig = FnDef {
        public,
        rest: rest.map(|(_, t)| t),
        optionals,
        keys,
        bounds: by_param(bounds),
        ..FnDef::plain(type_params.clone(), required.into_iter().map(|(_, t)| t).collect(), ret.clone())
    };
    let ns = d.site.ns;
    let code_name = match &inst {
        Some(args) => {
            if reg.method(&owner, method).is_some() {
                return Err(Error::TypeError(format!(
                    "method {}::{}: `{}` has a `{}` for every instantiation already, so an `impl` of `{}` \
                     cannot define its own (a method is written either for every instantiation of a type \
                     or for each one it applies to)",
                    owner, method, owner, method, Type::Named(owner, args.clone())
                )));
            }
            d.inst_method(reg, &owner, method, args)?;
            reg.define_inst_method(owner, method, args.clone(), MethodDef { sig, instance, inst_args: Some(args.clone()) });
            method_specialization(&owner, method, args)
        }
        None => {
            let written = reg.inst_methods(&owner, method);
            if !written.is_empty() {
                let mut written_for: Vec<String> = written.iter().map(|(args, _)| format!("`{}`", Type::Named(owner, args.clone()))).collect();
                written_for.sort();
                return Err(Error::TypeError(format!(
                    "method {}::{}: `{}` is written for {} already, so it cannot also be written \
                     for every instantiation of `{}` (a method is written either for every \
                     instantiation of a type or for each one it applies to)",
                    owner,
                    method,
                    method,
                    written_for.join(", "),
                    owner
                )));
            }
            d.method(reg, &owner, method)?;
            reg.define_method(owner, method, MethodDef { sig, instance, inst_args: None });
            method
        }
    };

    let mut body = {
        let cx = Cx::new(reg, d.expander, ns, &bounded, self_type, d.notes);
        let locals_root = Locals::empty();
        let locals = locals_root.bind(bindings(&params, &locs))?;
        let mut body = check_named_body(&cx, heap, &locals, name, body, &ret)?;
        cx.settle(heap, &mut body)?;
        body
    };
    if !type_params.is_empty() {
        for t in &body {
            t.each_value(&mut |v| heap.push_permanent_root(v));
        }
        reg.set_template(Base::Method(owner, code_name), Some(Template { params, ret, body: std::mem::take(&mut body) }));
        return Ok(None);
    }
    reg.set_template(Base::Method(owner, code_name), None);
    let subst = Subst::default();
    let mut lw = Lowering { reg, subst: &subst, requests };
    let forms = lower_all(heap, &mut lw, &body)?;
    let form = reg.defmethod_form(heap, &owner, code_name, instance, &params, &ret, &forms)?;
    heap.push_root(form);
    Ok(Some(form))
}

/// The type the target of an `impl` names: its head names it.
pub(crate) fn receiver_type_path(heap: &Heap, reg: &Registry, ns: NsId, written: Value) -> Result<Path, Error> {
    let head = match written {
        Value::Cons(_) if is_type_application(heap, written) => heap.list_to_vec(written)?.get(1).copied(),
        other => Some(other),
    };
    if let Some(written @ Value::Path(_)) = head {
        let path = crate::types::written_path(heap, ns, written)?;
        return match reg.types.get(&path) {
            Some(TypeEntry::Type(_)) => Ok(path),
            _ => Err(Error::TypeError(format!("impl: `{}` is not a type with methods", path))),
        };
    }
    let Some(Value::Symbol(id)) = head else {
        return Err(Error::TypeError(format!(
            "impl: the target `{}` names no type — a method belongs to the type its `impl` names, and a function, trait object or pointer type names none; write a function outside the `impl`",
            crate::check::core::print(heap, written)
        )));
    };
    if let Some(p) = scalar_of_symbol(id).as_ref().and_then(prim_type_path) {
        return Ok(p);
    }
    match find_named(reg, ns, id, |n, key| reg.types.get(&Path::of_symbol(n, key)).cloned()) {
        Some((path, TypeEntry::Type(_))) => Ok(path),
        _ => Err(Error::TypeError(format!("impl: `{}` is not a type with methods", heap.symbol_spelling(id)))),
    }
}
