//! The functions of the runtime that compiled code calls, by name.
//!
//! Code compiled into a live image calls them by address. Code compiled for
//! a program built ahead of time calls them by name instead, since the
//! address is not known until the program is linked:
//!
//! - in the image that does the building, `table` gives the JIT the address
//!   of each name;
//! - in the runtime built for wasm, each name is a function here that takes
//!   its arguments as compiled code passes them, one 64-bit word each, a
//!   value as two. On the machines the JIT runs on, that is how C passes a
//!   `Value` too, so the functions themselves can be called. In wasm C passes
//!   a `Value` by address, so a function here puts the words together and
//!   calls the real one.
//!
//! Each line names a function, its module, and its parameters: `w` for a
//! word (an int, an address, a position) and `v` for a value.

#[cfg(any(feature = "compiler", target_arch = "wasm32"))]
macro_rules! runtime_functions {
    ($with:ident) => {
        $with! {
            mira_frames in crate::runtime ();
            mira_restart_wanted in crate::runtime (w);
            mira_again in crate::runtime (w w w);
            mira_safepoint in crate::runtime ();
            mira_binary in crate::runtime (w v v);
            mira_bad_shift in crate::runtime (w w);
            mira_int_overflow in crate::runtime (w w w);
            mira_division_by_zero in crate::runtime (w);
            mira_unary in crate::runtime (w v);
            mira_global_set in crate::runtime (w v);
            mira_global_assign in crate::runtime (w v w);
            mira_unbound in crate::runtime (w w);
            mira_method in crate::runtime (w w w w);
            mira_not_callable in crate::runtime (v w);
            mira_not_bool in crate::runtime (v w);
            mira_arity in crate::runtime (w w w);
            mira_expected in crate::runtime (v w w);
            mira_expected_array in crate::runtime (v w w w);
            mira_expected_struct in crate::runtime (v w w w);
            mira_expected_maybe in crate::runtime (v w w w);
            mira_was_none in crate::runtime (w w w);
            mira_none_field in crate::runtime (w w w);
            mira_instance in crate::runtime (v w);
            mira_bad_substitute in crate::runtime (v w w);
            mira_tuple in crate::runtime (w w);
            mira_tuple_items in crate::runtime (v w);
            mira_no_match in crate::runtime (v w);
            mira_no_fit in crate::runtime (v w);
            mira_closure in crate::runtime (w w w w w w w);
            mira_box in crate::runtime (v);
            mira_define in crate::runtime (w v w);
            mira_make_named in crate::runtime (v w w w);
            mira_default in crate::runtime (w w);
            mira_define_struct in crate::runtime (w w w);
            mira_try_begin in crate::runtime ();
            mira_try_end in crate::runtime (w);
            mira_try_caught in crate::runtime (w);
            mira_define_unit in crate::runtime (w w);
            mira_define_enum in crate::runtime (w w);
            mira_struct in crate::runtime (w w);
            mira_field in crate::runtime (v w w);
            mira_with in crate::runtime (w w v);
            mira_with_named in crate::runtime (v w v w);
            mira_str_concat in crate::runtime (w w);
            mira_int_str in crate::runtime (w);
            mira_float_str in crate::runtime (w);
            mira_floats in crate::graphics (w w);
            mira_is_array in crate::graphics (v w);
            mira_array in crate::graphics (w w w);
            mira_array_filled in crate::graphics (w w v v);
            mira_out_of_range in crate::graphics (w w w);
            mira_pixel_get in crate::graphics (w w w w w);
            mira_pixel_set in crate::graphics (w w w w w);
            mira_zero_step in crate::graphics (w);
            mira_for_start in crate::graphics (v w);
            mira_for_length in crate::graphics (v w);
            mira_for_item in crate::graphics (v w);
            mira_is_map in crate::map (v w);
            mira_map in crate::map (w w w);
            mira_map_get in crate::map (w v);
            mira_map_set in crate::map (w v v);
            mira_random in crate::random ();
            mira_random_int in crate::random (w w);
            mira_str_len in crate::text (w);
            mira_str_chars in crate::text (w);
            mira_cstr in crate::ffi (w w);
            mira_address in crate::ffi (w w w w);
            mira_from_cstr in crate::ffi (w);
            mira_callback in crate::ffi (w w w w w);
            mira_pack in crate::cstruct (w w w w);
            mira_unpack in crate::cstruct (w w);
        }
    };
}

/// The name compiled code knows the safe point flag by (`runtime::SAFEPOINT`).
pub const SAFEPOINT_FLAG: &str = "mira_safepoint_flag";

/// The name of the table that holds the address of each object that
/// compiled code refers to (`frozen`): one 64-bit word for each.
pub const OBJECTS: &str = "mira_objects";

#[cfg(feature = "compiler")]
macro_rules! addresses {
    ($($name:ident in $($module:ident)::+ ($($kind:ident)*);)*) => {
        /// Every function with its address in this process.
        pub fn table() -> Vec<(&'static str, usize)> {
            vec![$((stringify!($name), $($module)::+::$name as *const () as usize)),*]
        }
    };
}

#[cfg(feature = "compiler")]
runtime_functions!(addresses);

/// The name of the function at an address, if compiled code may call it.
///
/// This asks that a runtime function has one address, the same wherever it
/// is taken. An optimised build of `mira` gives a small function a copy for
/// each part of the compiler that mentions it, so each is `#[inline(never)]`.
#[cfg(feature = "compiler")]
pub fn name_of(addr: usize) -> Option<&'static str> {
    static NAMES: std::sync::OnceLock<std::collections::HashMap<usize, &'static str>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| table().into_iter().map(|(name, addr)| (addr, name)).collect()).get(&addr).copied()
}

#[cfg(target_arch = "wasm32")]
mod words {
    use crate::value::Value;

    /// A parameter that compiled code passes as one word.
    pub trait Word {
        fn word(w: u64) -> Self;
    }

    impl Word for u64 {
        fn word(w: u64) -> u64 {
            w
        }
    }

    impl<T> Word for *const T {
        fn word(w: u64) -> *const T {
            w as usize as *const T
        }
    }

    impl<T> Word for *mut T {
        fn word(w: u64) -> *mut T {
            w as usize as *mut T
        }
    }

    macro_rules! entry {
        ($name:ident $function:path; ($($param:ident)*) ($($arg:expr,)*) ($($spare:ident)*)) => {
            #[export_name = stringify!($name)]
            pub unsafe extern "C" fn $name($($param: u64),*) -> Value {
                $function($($arg),*)
            }
        };
        ($name:ident $function:path; ($($param:ident)*) ($($arg:expr,)*) ($a:ident $($spare:ident)*) w $($rest:ident)*) => {
            entry!($name $function; ($($param)* $a) ($($arg,)* Word::word($a),) ($($spare)*) $($rest)*);
        };
        ($name:ident $function:path; ($($param:ident)*) ($($arg:expr,)*) ($a:ident $b:ident $($spare:ident)*) v $($rest:ident)*) => {
            entry!($name $function; ($($param)* $a $b) ($($arg,)* Value { tag: $a, bits: $b },) ($($spare)*) $($rest)*);
        };
    }

    macro_rules! entries {
        ($($name:ident in $($module:ident)::+ ($($kind:ident)*);)*) => {
            $(entry!($name $($module)::+::$name; () () (a b c d e f g h i j k l) $($kind)*);)*
        };
    }

    runtime_functions!(entries);
}
