// SysGraf allocation regression and upstream semantic oracle.
use super::{Type, TypeKind, TypeRef, equal, is_sub_schema_of, subsume};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    sync::Arc,
};
struct Counter;
thread_local! {static ACTIVE:Cell<bool>=const{Cell::new(false)};static ALLOCS:Cell<usize>=const{Cell::new(0)};}
#[global_allocator]
static ALLOCATOR: Counter = Counter;
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if ACTIVE.try_with(Cell::get).unwrap_or(false) {
            let _ = ALLOCS.try_with(|n| n.set(n.get() + 1));
        }
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if ACTIVE.try_with(Cell::get).unwrap_or(false) {
            let _ = ALLOCS.try_with(|v| v.set(v.get() + 1));
        }
        unsafe { System.realloc(p, l, n) }
    }
}
fn measured(f: impl FnOnce() -> bool) -> (bool, usize) {
    ALLOCS.set(0);
    ACTIVE.set(true);
    let v = f();
    ACTIVE.set(false);
    (v, ALLOCS.get())
}
fn fixture() -> (TypeRef, TypeRef) {
    let items: Vec<_> = (0..64)
        .map(|i| Arc::new(Type::str_lit(&format!("item_{i}_日"))))
        .collect();
    (Type::union_ref(&items), Arc::new(Type::str_lit("absent")))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn union_members_are_not_copied_during_subtyping() {
        let (union, missing) = fixture();
        for (left, right) in [(union.clone(), missing.clone()), (missing, union)] {
            let (expected, native) =
                measured(|| original_subsume(left.clone(), right.clone(), false));
            assert!(
                native > 0,
                "allocation counter must observe the native vector copy"
            );
            let (actual, allocs) = measured(|| subsume(left, right, false));
            assert_eq!(actual, expected);
            assert_eq!(
                allocs, 0,
                "union traversal must not allocate temporary vectors"
            );
        }
    }
    #[test]
    fn nested_union_results_match_native_for_both_any_modes() {
        let (union, missing) = fixture();
        let mut types = vec![
            union.clone(),
            missing,
            Arc::new(Type::ANY),
            Arc::new(Type::NONE),
            Arc::new(Type::STR),
            Arc::new(Type::INT),
            Arc::new(Type::FLOAT),
            Arc::new(Type::BOOL),
            Type::union_ref(&[]),
            Type::union_ref(&[union.clone(), Arc::new(Type::INT)]),
        ];
        let original = types.clone();
        for t in original {
            types.push(Type::list_ref(t.clone()));
            types.push(Type::dict_ref(Arc::new(Type::STR), t));
        }
        for a in &types {
            for b in &types {
                for check in [false, true] {
                    assert_eq!(
                        subsume(a.clone(), b.clone(), check),
                        original_subsume(a.clone(), b.clone(), check),
                        "{} vs {} check={check}",
                        a.ty_str(),
                        b.ty_str()
                    );
                }
            }
        }
    }
}

pub fn original_subsume(ty_lhs: TypeRef, ty_rhs: TypeRef, check_left_any: bool) -> bool {
    if (check_left_any && ty_lhs.is_any()) || (ty_rhs.is_any() || ty_lhs.is_none()) {
        true
    } else if ty_lhs.is_union() {
        let types = ty_lhs.union_types();
        types
            .iter()
            .all(|ty| original_subsume(ty.clone(), ty_rhs.clone(), false))
    } else if ty_rhs.is_union() {
        let types = ty_rhs.union_types();
        types
            .iter()
            .any(|ty| original_subsume(ty_lhs.clone(), ty.clone(), false))
    } else if ty_lhs.is_schema() {
        match &ty_rhs.kind {
            TypeKind::Schema(ty_rhs_schema) => {
                is_sub_schema_of(&ty_lhs.into_schema_type(), ty_rhs_schema)
            }
            _ => false,
        }
    } else if ty_lhs.is_int() && ty_rhs.is_float() {
        true
    } else if ty_lhs.is_number_multiplier() && ty_rhs.is_number_multiplier() {
        let ty_lhs = ty_lhs.into_number_multiplier();
        let ty_rhs = ty_rhs.into_number_multiplier();
        if ty_lhs.is_literal && ty_rhs.is_literal {
            ty_lhs.raw_value == ty_rhs.raw_value && ty_lhs.binary_suffix == ty_rhs.binary_suffix
        } else if ty_lhs.is_literal && !ty_rhs.is_literal {
            true
        } else {
            ty_lhs.is_literal || !ty_rhs.is_literal
        }
    } else if ty_lhs.is_primitive() && ty_rhs.is_primitive() {
        ty_lhs.kind == ty_rhs.kind
    } else if ty_lhs.is_literal() {
        if ty_rhs.is_literal() {
            ty_lhs.kind == ty_rhs.kind
        } else if ty_rhs.is_primitive() {
            // float_lit -> float
            // int_lit -> int
            // bool_lit -> bool
            // str_lit -> str
            // int_lit/bool_lit -> float
            if ty_rhs.is_float() && !ty_lhs.is_str() {
                true
            } else {
                ty_lhs.ty_str().contains(&ty_rhs.ty_str())
            }
        } else {
            false
        }
    } else if ty_lhs.is_list() && ty_rhs.is_list() {
        original_subsume(ty_lhs.list_item_ty(), ty_rhs.list_item_ty(), check_left_any)
    } else if ty_lhs.is_dict() && ty_rhs.is_dict() {
        let (ty_lhs_key, ty_lhs_val) = ty_lhs.dict_entry_ty();
        let (ty_rhs_key, ty_rhs_val) = ty_rhs.dict_entry_ty();
        original_subsume(ty_lhs_key, ty_rhs_key, check_left_any)
            && original_subsume(ty_lhs_val, ty_rhs_val, check_left_any)
    } else if ty_lhs.is_str() && ty_rhs.is_literal() && ty_rhs.is_str() {
        true
    } else if ty_lhs.is_func() && ty_rhs.is_func() {
        let ty_lhs_fn_ty = ty_lhs.into_func_type();
        let ty_rhs_fn_ty = ty_rhs.into_func_type();
        let mut is_ok = ty_lhs_fn_ty.params.len() == ty_rhs_fn_ty.params.len();
        for (ty_lhs_param, ty_rhs_param) in
            ty_lhs_fn_ty.params.iter().zip(ty_rhs_fn_ty.params.iter())
        {
            is_ok = is_ok
                && (original_subsume(
                    ty_rhs_param.ty.clone(),
                    ty_lhs_param.ty.clone(),
                    check_left_any,
                ));
        }
        is_ok = is_ok
            && (original_subsume(
                ty_lhs_fn_ty.return_ty.clone(),
                ty_rhs_fn_ty.return_ty.clone(),
                check_left_any,
            ));
        is_ok
    } else {
        equal(ty_lhs, ty_rhs)
    }
}
