// Each handle and audit entry refer to the same executable declaration.
macro_rules! queries {
    ($($module:ident($card:expr) { $($name:ident: $kind:ident($clause:expr, $($argument:expr),+)),* $(,)? })*) => {
        $(pub(crate) mod $module {
            $(pub(crate) static $name: super::super::$kind = super::super::$kind::declared(
                $card, $clause, concat!(stringify!($module), "::", stringify!($name)), $($argument),+
            );)*
        })*
        pub(super) static ALL: &[super::QueryDeclaration] = &[
            $($(super::QueryDeclaration::$kind(&$module::$name),)*)*
        ];
    };
}
include!(concat!(env!("OUT_DIR"), "/queries_catalog_data.rs"));
