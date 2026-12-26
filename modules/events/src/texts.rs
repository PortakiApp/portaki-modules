//! Les textes du module, lus une seule fois.
//!
//! `bundle_text!` relit tous les fichiers de langue à chaque appel, environ dix millions
//! d'instructions : la même erreur sur chaque ligne d'un formulaire épuisait le budget de calcul.

use std::cell::RefCell;
use std::collections::BTreeMap;

use portaki_sdk::contracts::i18n::I18nText;

/// `bundle_text!` sans variable, gardé d'un appel à l'autre : ces textes sont ceux du binaire,
/// les mêmes pour tous les logements.
macro_rules! cached_text {
    // `tt` et non `expr` : `bundle_text!` ne vérifie à la compilation qu'une clé littérale nue.
    ($key:tt) => {
        $crate::texts::once($key, || portaki_sdk::bundle_text!($key))
    };
    ($key:expr) => {{
        let key: &'static str = $key;
        cached_text!(key)
    }};
}
pub(crate) use cached_text;

pub(crate) fn once(key: &'static str, read: impl FnOnce() -> I18nText) -> I18nText {
    thread_local! {
        static READ: RefCell<BTreeMap<&'static str, I18nText>> = const { RefCell::new(BTreeMap::new()) };
    }
    READ.with_borrow_mut(|texts| texts.entry(key).or_insert_with(read).clone())
}
