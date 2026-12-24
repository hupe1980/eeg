//! Where an answer comes from: the provisions of the statute it rests on.

use core::fmt;

use crate::Date;

/// A version of the statute, as enacted and amended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub enum Law {
    /// EEG 2000, cited for the support period of plants commissioned before 2004-08-01.
    Eeg2000,
    /// EEG 2004, cited for the support period of plants commissioned 2004-08-01 – 2008.
    Eeg2004,
    /// EEG 2009, cited for the support period of plants commissioned 2009 – 2011.
    Eeg2009,
    /// EEG 2012, cited for the support period of plants commissioned 2012 – 2014-07-31.
    Eeg2012,
    /// EEG 2014 (BGBl. 2014 I S. 1066).
    Eeg2014,
    /// EEG 2017.
    Eeg2017,
    /// EEG 2021.
    Eeg2021,
    /// EEG 2023 (the EEG 2014 statute as amended from 01.01.2023).
    Eeg2023,
    /// EEG 2027 (the statute as amended by BGBl. 2026 I Nr. 426, § 8 by Nr. 425), in force from
    /// 2027-01-01. Its payments await EU approval: [`Cited::held`].
    Eeg2027,
}

impl fmt::Display for Law {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Law::Eeg2000 => "EEG 2000",
            Law::Eeg2004 => "EEG 2004",
            Law::Eeg2009 => "EEG 2009",
            Law::Eeg2012 => "EEG 2012",
            Law::Eeg2014 => "EEG 2014",
            Law::Eeg2017 => "EEG 2017",
            Law::Eeg2021 => "EEG 2021",
            Law::Eeg2023 => "EEG 2023",
            Law::Eeg2027 => "EEG 2027",
        })
    }
}

/// A provision: paragraph, law and, where it matters, the Fassung (the text as in force on a
/// date).
///
/// `Display` gives the German citation: `§ 51 Abs. 1 EEG 2023 (F. 24.02.2025)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Norm")]
pub struct Provision {
    /// The law.
    pub law: Law,
    /// The Fassung, when the provision is applied as in force on that date.
    pub fassung: Option<Date>,
    /// The paragraph, e.g. `§ 51 Abs. 1`.
    pub para: &'static str,
}

impl Provision {
    pub(crate) const fn of(law: Law, para: &'static str) -> Provision {
        Provision { law, fassung: None, para }
    }

    pub(crate) const fn as_of(law: Law, para: &'static str, fassung: Date) -> Provision {
        Provision { law, fassung: Some(fassung), para }
    }
}

impl fmt::Display for Provision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.para, self.law)?;
        if let Some(d) = self.fassung {
            write!(f, " (F. {:02}.{:02}.{})", d.day(), d.month(), d.year())?;
        }
        Ok(())
    }
}

const CAPACITY: usize = 8;

/// The provisions an answer rests on, in the order they were applied.
///
/// A small inline list, without allocation: [`Basis::iter`] walks it, [`Basis::cites`] tests it;
/// `Display` joins the citations with ` · `.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Basis {
    items: [Option<Provision>; CAPACITY],
    len: u8,
}

impl Basis {
    pub(crate) const EMPTY: Basis = Basis { items: [None; CAPACITY], len: 0 };

    pub(crate) fn from_slice(provisions: &[Provision]) -> Basis {
        let mut b = Basis::EMPTY;
        for p in provisions {
            b = b.with(*p);
        }
        b
    }

    /// This basis with one more provision. Beyond the inline capacity the provision is dropped,
    /// which the crate's own call sites never reach (checked in tests).
    pub(crate) fn with(mut self, p: Provision) -> Basis {
        if (self.len as usize) < CAPACITY {
            self.items[self.len as usize] = Some(p);
            self.len += 1;
        }
        self
    }

    pub(crate) fn extend(mut self, other: Basis) -> Basis {
        for p in other.iter() {
            self = self.with(p);
        }
        self
    }

    /// The provisions, in order.
    pub fn iter(&self) -> impl Iterator<Item = Provision> + '_ {
        self.items[..self.len as usize].iter().flatten().copied()
    }

    /// The number of provisions.
    pub fn len(&self) -> usize {
        self.len as usize
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Whether a provision with this paragraph and law is part of the basis.
    pub fn cites(&self, law: Law, para: &str) -> bool {
        self.iter().any(|p| p.law == law && p.para == para)
    }
}

impl fmt::Debug for Basis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl fmt::Display for Basis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, p) in self.iter().enumerate() {
            if i > 0 {
                f.write_str(" · ")?;
            }
            write!(f, "{p}")?;
        }
        Ok(())
    }
}

/// An answer and the provisions it rests on.
///
/// ```
/// # use eeg::{Date, Kilowatt, Plant, Solar};
/// # use rust_decimal_macros::dec;
/// let plant = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2026, 8, 15)?);
/// let value = plant.applicable_value(Date::ymd(2026, 9, 1)?)?;
/// assert_eq!(value.to_string(),
///     "8.10 ct/kWh — § 48 Abs. 2 EEG 2023 (F. 15.05.2024) · § 101 Abs. 1 EEG 2023 · § 49 Abs. 1 EEG 2023");
/// # Ok::<(), eeg::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Rechtsgrundlage")]
pub struct Cited<T> {
    value: T,
    basis: Basis,
    held: Option<Provision>,
}

impl<T> Cited<T> {
    pub(crate) fn new(value: T, basis: Basis) -> Cited<T> {
        Cited { value, basis, held: None }
    }

    /// This answer, held back by `provision` (see [`Cited::held`]).
    pub(crate) fn held_by(self, provision: Option<Provision>) -> Cited<T> {
        Cited { held: provision, ..self }
    }

    /// The provision that holds the answer back, if one does: the answer is the law's, but may be
    /// applied only once its condition is met. For plants under EEG 2027, and older ones opted into
    /// its negative-price rule, this is § 104 Abs. 1 —
    /// EU state-aid approval, announced in the Bundesanzeiger — until the crate records the
    /// approval's date. A held amount is provisional.
    #[doc(alias = "Beihilfevorbehalt")]
    pub fn held(&self) -> Option<Provision> {
        self.held
    }

    /// The answer.
    pub fn value(&self) -> &T {
        &self.value
    }

    /// The provisions it rests on.
    pub fn basis(&self) -> &Basis {
        &self.basis
    }

    /// The answer, without its basis.
    pub fn into_value(self) -> T {
        self.value
    }
}

impl<T: fmt::Display> fmt::Display for Cited<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.fmt(f)?;
        write!(f, " — {}", self.basis)?;
        match self.held {
            Some(p) => write!(f, ", held by {p}"),
            None => Ok(()),
        }
    }
}
