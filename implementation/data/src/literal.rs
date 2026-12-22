//! Rust construction syntax for statically trusted literal shapes. Untrusted
//! input always goes through a bounded transport reader, never this macro.
#[macro_export]
macro_rules! value {
    (null) => { $crate::Value::Null };
    ([$($items:tt)*]) => { $crate::items!(@a [] $($items)* ,) };
    ({$($fields:tt)*}) => { $crate::items!(@m [] $($fields)* ,) };
    ($x:expr) => { $crate::to_value(&$x).expect("unsupported literal value") };
}

#[doc(hidden)]
#[macro_export]
macro_rules! items {
    (@a [$($out:expr,)*] $(,)?) => {$crate::Value::Array(vec![$($out,)*])};
    (@a [$($out:expr,)*] null, $($tail:tt)*) => { $crate::items!(@a [$($out,)* $crate::Value::Null,] $($tail)*) };
    (@a [$($out:expr,)*] [$($a:tt)*], $($tail:tt)*) => { $crate::items!(@a [$($out,)* $crate::value!([$($a)*]),] $($tail)*) };
    (@a [$($out:expr,)*] {$($m:tt)*}, $($tail:tt)*) => { $crate::items!(@a [$($out,)* $crate::value!({$($m)*}),] $($tail)*) };
    (@a [$($out:expr,)*] $x:expr, $($tail:tt)*) => { $crate::items!(@a [$($out,)* $crate::value!($x),] $($tail)*) };
    (@m [$($k:expr => $out:expr,)*] $(,)?) => {{
        #[allow(unused_mut)] let mut fields=$crate::Map::new();
        $(assert!(fields.insert(($k).to_string(), $out).is_none(),"repeated literal key");)*
        $crate::Value::Object(fields)
    }};
    (@m [$($k:expr => $out:expr,)*] $n:tt:null, $($tail:tt)*) => { $crate::items!(@m [$($k => $out,)* $n => $crate::Value::Null,] $($tail)*) };
    (@m [$($k:expr => $out:expr,)*] $n:tt:[$($a:tt)*], $($tail:tt)*) => { $crate::items!(@m [$($k => $out,)* $n => $crate::value!([$($a)*]),] $($tail)*) };
    (@m [$($k:expr => $out:expr,)*] $n:tt:{$($m:tt)*}, $($tail:tt)*) => { $crate::items!(@m [$($k => $out,)* $n => $crate::value!({$($m)*}),] $($tail)*) };
    (@m [$($k:expr => $out:expr,)*] $n:tt:$x:expr, $($tail:tt)*) => { $crate::items!(@m [$($k => $out,)* $n => $crate::value!($x),] $($tail)*) };
}
