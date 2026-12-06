//! Conversions behind features: `serde`, `time`, `jiff`.

#[cfg(feature = "serde")]
mod serde_impls {
    use core::fmt;

    use rust_decimal::Decimal;
    use serde::de::{self, Deserializer, Visitor};
    use serde::ser::{SerializeStruct, Serializer};
    use serde::{Deserialize, Serialize};

    use crate::{Basis, Cited, Date, Price, Provision, QuarterHour};

    /// `{"ct_per_kwh": "8.10"}`: the unit travels with the number.
    impl Serialize for Price {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            let mut st = s.serialize_struct("Price", 1)?;
            st.serialize_field("ct_per_kwh", &self.as_ct_per_kwh())?;
            st.end()
        }
    }

    /// A decimal from a string or an integer, exactly. A floating-point number is refused: it has
    /// already lost digits before it gets here.
    struct Exact(Decimal);

    impl<'de> Deserialize<'de> for Exact {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Exact, D::Error> {
            struct V;
            impl Visitor<'_> for V {
                type Value = Exact;
                fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str("a decimal as a string, e.g. \"8.10\", or an integer")
                }
                fn visit_str<E: de::Error>(self, v: &str) -> Result<Exact, E> {
                    Decimal::from_str_exact(v).map(Exact).map_err(|_| E::custom("not an exact decimal"))
                }
                fn visit_i64<E: de::Error>(self, v: i64) -> Result<Exact, E> {
                    Ok(Exact(Decimal::from(v)))
                }
                fn visit_u64<E: de::Error>(self, v: u64) -> Result<Exact, E> {
                    Ok(Exact(Decimal::from(v)))
                }
            }
            d.deserialize_any(V)
        }
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct PriceRepr {
        ct_per_kwh: Option<Exact>,
        eur_per_mwh: Option<Exact>,
    }

    /// Accepts `{"ct_per_kwh": "8.10"}` or `{"eur_per_mwh": "-5.2"}`, exactly one; the number as a
    /// string or an integer, never a float.
    impl<'de> Deserialize<'de> for Price {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Price, D::Error> {
            match PriceRepr::deserialize(d)? {
                PriceRepr { ct_per_kwh: Some(v), eur_per_mwh: None } => Ok(Price::ct_per_kwh(v.0)),
                PriceRepr { ct_per_kwh: None, eur_per_mwh: Some(v) } => Ok(Price::eur_per_mwh(v.0)),
                _ => Err(de::Error::custom("a price needs exactly one of ct_per_kwh, eur_per_mwh")),
            }
        }
    }

    /// `"2026-08-15"`.
    impl Serialize for Date {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.collect_str(self)
        }
    }

    impl<'de> Deserialize<'de> for Date {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Date, D::Error> {
            struct V;
            impl Visitor<'_> for V {
                type Value = Date;
                fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str("a date as YYYY-MM-DD")
                }
                fn visit_str<E: de::Error>(self, v: &str) -> Result<Date, E> {
                    let b = v.as_bytes();
                    let num = |r: core::ops::Range<usize>| {
                        v.get(r)
                            .filter(|s| s.bytes().all(|c| c.is_ascii_digit()))
                            .and_then(|s| s.parse::<i32>().ok())
                    };
                    match (b.len(), b.get(4), b.get(7), num(0..4), num(5..7), num(8..10)) {
                        (10, Some(b'-'), Some(b'-'), Some(y), Some(m), Some(d)) => {
                            Date::ymd(y, m as u8, d as u8).map_err(E::custom)
                        }
                        _ => Err(E::custom("expected YYYY-MM-DD")),
                    }
                }
            }
            d.deserialize_str(V)
        }
    }

    /// Seconds since the Unix epoch.
    impl Serialize for QuarterHour {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.serialize_i64(self.unix_seconds())
        }
    }

    impl<'de> Deserialize<'de> for QuarterHour {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<QuarterHour, D::Error> {
            QuarterHour::from_unix_seconds(i64::deserialize(d)?).map_err(de::Error::custom)
        }
    }

    /// The German citation.
    impl Serialize for Provision {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.collect_str(self)
        }
    }

    impl Serialize for Basis {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.collect_seq(self.iter())
        }
    }

    /// `{"value": …, "basis": ["§ 48 Abs. 2 EEG 2023 (F. 15.05.2024)", …]}`.
    impl<T: Serialize> Serialize for Cited<T> {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            let mut st = s.serialize_struct("Cited", 2)?;
            st.serialize_field("value", self.value())?;
            st.serialize_field("basis", self.basis())?;
            st.end()
        }
    }
}

#[cfg(feature = "time")]
mod time_impls {
    use crate::{Date, Error, QuarterHour};

    impl TryFrom<time::OffsetDateTime> for QuarterHour {
        type Error = Error;
        /// The quarter hour starting at that instant; fails unless it is on a boundary.
        fn try_from(t: time::OffsetDateTime) -> Result<QuarterHour, Error> {
            if t.nanosecond() != 0 {
                return Err(Error::InvalidTime { seconds: t.unix_timestamp() });
            }
            QuarterHour::from_unix_seconds(t.unix_timestamp())
        }
    }

    impl From<QuarterHour> for time::OffsetDateTime {
        fn from(q: QuarterHour) -> time::OffsetDateTime {
            // In range by construction: years 1900 – 2200.
            time::OffsetDateTime::from_unix_timestamp(q.unix_seconds())
                .unwrap_or(time::OffsetDateTime::UNIX_EPOCH)
        }
    }

    impl TryFrom<time::Date> for Date {
        type Error = Error;
        fn try_from(d: time::Date) -> Result<Date, Error> {
            Date::ymd(d.year(), d.month() as u8, d.day())
        }
    }
}

#[cfg(feature = "jiff")]
mod jiff_impls {
    use crate::{Date, Error, QuarterHour};

    impl TryFrom<jiff::Timestamp> for QuarterHour {
        type Error = Error;
        /// The quarter hour starting at that instant; fails unless it is on a boundary.
        fn try_from(t: jiff::Timestamp) -> Result<QuarterHour, Error> {
            if t.subsec_nanosecond() != 0 {
                return Err(Error::InvalidTime { seconds: t.as_second() });
            }
            QuarterHour::from_unix_seconds(t.as_second())
        }
    }

    impl From<QuarterHour> for jiff::Timestamp {
        fn from(q: QuarterHour) -> jiff::Timestamp {
            // In range by construction: years 1900 – 2200.
            jiff::Timestamp::from_second(q.unix_seconds()).unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        }
    }

    impl TryFrom<jiff::civil::Date> for Date {
        type Error = Error;
        fn try_from(d: jiff::civil::Date) -> Result<Date, Error> {
            Date::ymd(i32::from(d.year()), d.month() as u8, d.day() as u8)
        }
    }
}
