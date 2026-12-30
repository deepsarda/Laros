//! The currencies: each a record with no fields, and `Currency` the union of them (API reference
//! → 1.9 `Money<C>`, `Currency` and `Rounding` → `Currency`). Their names never crowd a scope:
//! one is written bare only where a currency is expected (Types → Money and Currency, rule 2),
//! and resolving reads one bare only as `Money`'s type argument, the one such place a type
//! names; the others wait for type checking, like a union's case.

/// Every currency, by its name (its ISO 4217 code with only the first letter capital), sorted
/// (byte order), with whether ISO 4217 has withdrawn it: the 155 current ones and the 10
/// withdrawn since 2016, which stay readable.
const CURRENCIES: &[(&str, bool)] = &[
    ("Aed", false),
    ("Afn", false),
    ("All", false),
    ("Amd", false),
    ("Ang", true),
    ("Aoa", false),
    ("Ars", false),
    ("Aud", false),
    ("Awg", false),
    ("Azn", false),
    ("Bam", false),
    ("Bbd", false),
    ("Bdt", false),
    ("Bgn", true),
    ("Bhd", false),
    ("Bif", false),
    ("Bmd", false),
    ("Bnd", false),
    ("Bob", false),
    ("Brl", false),
    ("Bsd", false),
    ("Btn", false),
    ("Bwp", false),
    ("Byn", false),
    ("Byr", true),
    ("Bzd", false),
    ("Cad", false),
    ("Cdf", false),
    ("Chf", false),
    ("Clp", false),
    ("Cny", false),
    ("Cop", false),
    ("Crc", false),
    ("Cuc", true),
    ("Cup", false),
    ("Cve", false),
    ("Czk", false),
    ("Djf", false),
    ("Dkk", false),
    ("Dop", false),
    ("Dzd", false),
    ("Egp", false),
    ("Ern", false),
    ("Etb", false),
    ("Eur", false),
    ("Fjd", false),
    ("Fkp", false),
    ("Gbp", false),
    ("Gel", false),
    ("Ghs", false),
    ("Gip", false),
    ("Gmd", false),
    ("Gnf", false),
    ("Gtq", false),
    ("Gyd", false),
    ("Hkd", false),
    ("Hnl", false),
    ("Hrk", true),
    ("Htg", false),
    ("Huf", false),
    ("Idr", false),
    ("Ils", false),
    ("Inr", false),
    ("Iqd", false),
    ("Irr", false),
    ("Isk", false),
    ("Jmd", false),
    ("Jod", false),
    ("Jpy", false),
    ("Kes", false),
    ("Kgs", false),
    ("Khr", false),
    ("Kmf", false),
    ("Kpw", false),
    ("Krw", false),
    ("Kwd", false),
    ("Kyd", false),
    ("Kzt", false),
    ("Lak", false),
    ("Lbp", false),
    ("Lkr", false),
    ("Lrd", false),
    ("Lsl", false),
    ("Lyd", false),
    ("Mad", false),
    ("Mdl", false),
    ("Mga", false),
    ("Mkd", false),
    ("Mmk", false),
    ("Mnt", false),
    ("Mop", false),
    ("Mro", true),
    ("Mru", false),
    ("Mur", false),
    ("Mvr", false),
    ("Mwk", false),
    ("Mxn", false),
    ("Myr", false),
    ("Mzn", false),
    ("Nad", false),
    ("Ngn", false),
    ("Nio", false),
    ("Nok", false),
    ("Npr", false),
    ("Nzd", false),
    ("Omr", false),
    ("Pab", false),
    ("Pen", false),
    ("Pgk", false),
    ("Php", false),
    ("Pkr", false),
    ("Pln", false),
    ("Pyg", false),
    ("Qar", false),
    ("Ron", false),
    ("Rsd", false),
    ("Rub", false),
    ("Rwf", false),
    ("Sar", false),
    ("Sbd", false),
    ("Scr", false),
    ("Sdg", false),
    ("Sek", false),
    ("Sgd", false),
    ("Shp", false),
    ("Sle", false),
    ("Sll", true),
    ("Sos", false),
    ("Srd", false),
    ("Ssp", false),
    ("Std", true),
    ("Stn", false),
    ("Svc", false),
    ("Syp", false),
    ("Szl", false),
    ("Thb", false),
    ("Tjs", false),
    ("Tmt", false),
    ("Tnd", false),
    ("Top", false),
    ("Try", false),
    ("Ttd", false),
    ("Twd", false),
    ("Tzs", false),
    ("Uah", false),
    ("Ugx", false),
    ("Usd", false),
    ("Uyu", false),
    ("Uzs", false),
    ("Ved", false),
    ("Vef", true),
    ("Ves", false),
    ("Vnd", false),
    ("Vuv", false),
    ("Wst", false),
    ("Xaf", false),
    ("Xcd", false),
    ("Xcg", false),
    ("Xof", false),
    ("Xpf", false),
    ("Yer", false),
    ("Zar", false),
    ("Zmw", false),
    ("Zwg", false),
    ("Zwl", true),
];

/// A currency: an index into the table.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CurrencyId(u8);

impl CurrencyId {
    /// Every currency, sorted by its name.
    pub fn all() -> impl ExactSizeIterator<Item = Self> {
        (0..CURRENCIES.len() as u8).map(Self)
    }

    /// The currency named `name`, like `Inr`.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        let index = CURRENCIES
            .binary_search_by(|&(currency, _)| currency.cmp(name))
            .ok()?;
        u8::try_from(index).ok().map(Self)
    }

    /// Its place in the table, which is that of its case in `Currency`.
    #[must_use]
    pub fn index(self) -> usize {
        usize::from(self.0)
    }

    /// The name, as code writes it: `Inr`.
    #[must_use]
    pub fn name(self) -> &'static str {
        CURRENCIES[self.index()].0
    }

    /// The digits after the point, from ISO 4217: 2 where 100 of the smallest coin make 1.
    #[must_use]
    pub fn minor_digits(self) -> usize {
        match self.name() {
            "Bif" | "Byr" | "Clp" | "Djf" | "Gnf" | "Isk" | "Jpy" | "Kmf" | "Krw" | "Pyg"
            | "Rwf" | "Ugx" | "Vnd" | "Vuv" | "Xaf" | "Xof" | "Xpf" => 0,
            "Bhd" | "Iqd" | "Jod" | "Kwd" | "Lyd" | "Omr" | "Tnd" => 3,
            _ => 2,
        }
    }

    /// Whether ISO 4217 has withdrawn it. A withdrawn currency stays in `Currency`, and
    /// decodes, formats, compares and adds as before.
    #[must_use]
    pub fn is_withdrawn(self) -> bool {
        CURRENCIES[self.index()].1
    }
}

impl std::fmt::Debug for CurrencyId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("CurrencyId").field(&self.name()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sorted_with_155_current_and_10_withdrawn_currencies() {
        assert!(u8::try_from(CURRENCIES.len()).is_ok());
        for pair in CURRENCIES.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "{} must come before {}",
                pair[0].0,
                pair[1].0
            );
        }
        let withdrawn = CURRENCIES.iter().filter(|&&(_, gone)| gone).count();
        assert_eq!((CURRENCIES.len() - withdrawn, withdrawn), (155, 10));
    }

    #[test]
    fn a_currency_is_found_by_its_exact_name() {
        let inr = CurrencyId::of("Inr").expect("Inr is a currency");
        assert_eq!((inr.name(), inr.is_withdrawn()), ("Inr", false));
        assert!(
            CurrencyId::of("Bgn")
                .expect("Bgn is a currency")
                .is_withdrawn()
        );
        assert_eq!(CurrencyId::of("INR"), None);
        assert_eq!(CurrencyId::of("Show"), None);
    }
}
