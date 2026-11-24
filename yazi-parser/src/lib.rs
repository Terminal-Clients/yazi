mod macros;

#[doc(hidden)]
pub use pastey;

yazi_macro::mod_pub!(app cmp confirm help input mgr notify pick spark spot tasks which);

yazi_macro::mod_flat!(arrow void);
