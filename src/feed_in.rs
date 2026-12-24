//! Export limits and remote control under § 9 EEG 2023 and EEG 2027, earlier solar included.

use core::fmt;

use rust_decimal::Decimal;

use crate::data::*;
use crate::provision::{Basis, Cited, Provision};
use crate::{Date, Error, Fact, Kilowatt, Plant, Solar, Subject, Technology, Version};

/// The § 9 duties at the grid connection on a given day. Check both the maximum export
/// share and the grid operator’s right to control output remotely.
///
/// For grid-feeding solar installations commissioned in 2012–22, see [`LegacyControl`].
///
/// | Plant, commissioned (or bid) from 2027 | Until the control test | From it |
/// |---|---|---|
/// | 100 kW and more | remote control | remote control |
/// | second-segment solar, 20 – < 100 kW of its operator | 50 % and remote control | 50 % and remote control |
/// | other, 20 – < 100 kW, not direct-marketed | 60 % and remote control | remote control |
/// | other, 20 – < 100 kW, direct-marketed | remote control | remote control |
/// | under 20 kW, not direct-marketed | 50 % second segment, else 60 % | remote control |
/// | under 20 kW, direct-marketed | nothing | remote control |
/// | plug-in device up to 2 kW | nothing | nothing |
/// | declared zero-feed-in plant, until the declaration is withdrawn | zero | zero |
///
/// Between 20 and 100 kW the two duties stand together (§ 9 Abs. 2 S. 1 Nr. 2 lit. a "und"
/// lit. b). The second segment is solar on a building, at a noise barrier, or in a garden
/// ([`Solar::Building`], [`Solar::Garden`]; § 3 Nr. 41b).
///
/// Plants of 2023 – 2026, under § 9 EEG 2023 as amended from 2025-02-25 (and after 2026 by
/// § 100 Abs. 1 EEG 2027):
///
/// | Plant | Until the control test | From it |
/// |---|---|---|
/// | 100 kW and more | remote control | remote control |
/// | 25 – < 100 kW, not direct-marketed, from 2025-02-25 | 60 % and remote control | remote control |
/// | 25 – < 100 kW, otherwise | remote control | remote control |
/// | under 25 kW, not direct-marketed, from 2025-02-25 | 60 % | remote control |
/// | under 25 kW, otherwise | nothing | remote control |
///
/// Plants commissioned before 2025-02-25 have no 60 % (§ 100 Abs. 3b EEG 2023).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[doc(alias = "Wirkleistungsbegrenzung")]
#[doc(alias = "Einspeisebegrenzung")]
pub struct FeedInCap {
    /// At most this percent of the installed capacity behind the connection point: 50, 60, 70, or
    /// 0 for a declared zero-feed-in plant (§ 3 Nr. 36b). `None`: no fixed share.
    pub share: Option<Decimal>,
    /// The grid operator may reduce or regulate the feed-in remotely (§ 9 Abs. 1 S. 1 Nr. 2,
    /// Abs. 2 S. 1 Nr. 1, Nr. 2 lit. a).
    pub remote_control: bool,
}

impl FeedInCap {
    /// Neither a share nor remote control.
    pub const NONE: FeedInCap = FeedInCap { share: None, remote_control: false };
    /// Remote control alone.
    pub const REMOTE_CONTROL: FeedInCap = FeedInCap { share: None, remote_control: true };
    /// A declared zero-feed-in plant: nothing beyond technically unavoidable, small amounts. No
    /// § 9 cap and no remote regulation applies to it (§ 9 Abs. 2c); the grid operator may still
    /// read its actual feed-in (§ 9 Abs. 1 S. 1 Nr. 2 lit. a).
    #[doc(alias = "Nulleinspeisung")]
    pub const ZERO: FeedInCap = FeedInCap { share: Some(Decimal::ZERO), remote_control: false };

    /// The share as a fraction of installed capacity: `0.5` for 50 %, `0` for zero feed-in, `None`
    /// where no fixed share applies. Multiply by the capacity behind the connection point.
    ///
    /// ```
    /// use eeg::FeedInCap;
    /// use rust_decimal_macros::dec;
    /// assert_eq!(FeedInCap::ZERO.ratio(), Some(dec!(0)));
    /// assert_eq!(FeedInCap::REMOTE_CONTROL.ratio(), None);
    /// ```
    pub fn ratio(self) -> Option<Decimal> {
        // 0, 50, 60 and 70 percent: exact, never out of range.
        self.share.map(|percent| (percent / Decimal::ONE_HUNDRED).normalize())
    }
}

impl fmt::Display for FeedInCap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const REMOTE: &str = "remote control by the grid operator";
        match (self.share, self.remote_control) {
            (Some(p), _) if p.is_zero() => f.write_str("zero feed-in"),
            (Some(p), false) => write!(f, "{p} % of installed capacity"),
            (Some(p), true) => write!(f, "{p} % of installed capacity and {REMOTE}"),
            (None, true) => f.write_str(REMOTE),
            (None, false) => f.write_str("no cap"),
        }
    }
}

/// The first successful test of the control path through the smart meter and control box
/// (§ 9 Abs. 2 S. 1, S. 3 EEG 2027). The temporary caps end on its date — not on the day the
/// smart meter is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Testung")]
#[doc(alias = "Steuerbarkeit")]
pub enum ControlTest {
    /// Not tested yet.
    Pending,
    /// Tested successfully on this date.
    Passed(Date),
}

/// The arrangement actually used by a solar site under § 9 EEG 2014, 2017 or 2021.
/// Only needed when the former law permitted either alternative and testing is pending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LegacyControl {
    /// Export was limited to 70% of installed capacity at the connection point.
    Limit70,
    /// The grid operator could reduce output remotely.
    RemoteControl,
    /// Effective removal following prior notice under § 100 Abs. 3a EEG 2023.
    /// At most 7 kW, from 2023-01-01 through 2025-02-25. The statutory wording
    /// “vor dem Ablauf” includes the final day despite the shorter wording in
    /// [Clearingstelle FAQ 70](https://www.clearingstelle-eeg-kwkg.de/haeufige-rechtsfrage/70).
    Released(Date),
}

/// The capacities § 9 Abs. 3 EEG 2027 adds up for the thresholds of § 9.
///
/// `site`: every solar plant on the same plot or building, whoever runs it, commissioned within
/// twelve consecutive months, this one included; building plants behind another connection
/// point and plug-in devices up to 2 kW do not count (S. 1 – 3). It decides the 20 kW and
/// 100 kW bands. `operator`: the part of it run by this plant's operator (S. 5). It decides the
/// permanent 50 % of § 9 Abs. 2b.
///
/// This is not the § 24 Abs. 1 group of [`Plant::with_threshold_capacity`], which counts plants
/// of the same kind on the same premises for payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "Anlagenzusammenfassung")]
pub struct CapGroup {
    site: Kilowatt,
    operator: Kilowatt,
}

impl CapGroup {
    /// Fails with [`Error::InvalidCapacity`] if the operator's part exceeds the site.
    pub fn new(site: Kilowatt, operator: Kilowatt) -> Result<CapGroup, Error> {
        if operator > site {
            return Err(Error::InvalidCapacity);
        }
        Ok(CapGroup { site, operator })
    }

    /// Every plant on the plot or building (§ 9 Abs. 3 S. 1).
    pub fn site(self) -> Kilowatt {
        self.site
    }

    /// The operator's plants on it (§ 9 Abs. 3 S. 5).
    pub fn operator(self) -> Kilowatt {
        self.operator
    }
}

fn cited(cap: FeedInCap, provisions: &[Provision]) -> Result<Cited<FeedInCap>, Error> {
    Ok(Cited::new(cap, Basis::from_slice(provisions)))
}

fn share(percent: Decimal, remote_control: bool) -> FeedInCap {
    FeedInCap { share: Some(percent), remote_control }
}

impl Plant {
    /// Determine the [`FeedInCap`] and cite the provisions in force for this plant on `on`.
    ///
    /// Dates before commissioning or before 2025-02-25 return [`Error::NoData`].
    /// Answers plants whose key date (commissioning, or an earlier bid date) is from 2027-01-01;
    /// plants of 2023 – 2026 for days from 2025-02-25, under § 9 EEG 2023 as amended then; and a
    /// declared zero-feed-in plant of any age from 2027-01-01 (§ 100 Abs. 10 EEG 2027), while the
    /// declaration stands ([`Plant::with_zero_feed_in`]).
    ///
    /// For grid-feeding solar commissioned in 2012–22, assessments start on 2025-02-25.
    /// Through 2020 sites up to 30 kW could choose remote control or a 70% limit.
    /// From 2021 through 2022-09-14 the ceiling was 25 kW. State [`LegacyControl`]
    /// where decisive. Later sites through 2022 up to 25 kW owe neither until tested.
    /// Larger sites and all successfully tested sites require remote control.
    /// Uncovered dates and cohorts return [`Error::NoData`] naming [`Subject::FeedInCap`].
    ///
    /// Asks, where the answer depends on it, whether the plant is direct-marketed
    /// ([`Plant::with_direct_marketing`]) and whether its control path is tested
    /// ([`Plant::with_control_test`]); [`Error::MissingFact`] names the one missing. The sizes are
    /// the plant's own unless [`Plant::with_cap_group`] states the § 9 Abs. 3 group.
    ///
    /// ```
    /// use eeg::{ControlTest, Date, FeedInCap, Kilowatt, Plant, Solar};
    /// use rust_decimal_macros::dec;
    ///
    /// let roof = Plant::solar(Solar::Building { full_feed_in: false }, Kilowatt::new(dec!(9.8))?, Date::ymd(2027, 3, 1)?)
    ///     .with_direct_marketing(false)
    ///     .with_control_test(ControlTest::Passed(Date::ymd(2028, 2, 10)?));
    /// let before = roof.feed_in_cap(Date::ymd(2028, 2, 9)?)?;
    /// assert_eq!(before.to_string(), "50 % of installed capacity — § 9 Abs. 2 S. 1 Nr. 3 lit. a EEG 2027");
    /// assert_eq!(roof.feed_in_cap(Date::ymd(2028, 2, 10)?)?.into_value(), FeedInCap::REMOTE_CONTROL);
    /// # Ok::<(), eeg::Error>(())
    /// ```
    #[doc(alias = "§ 9")]
    #[doc(alias = "70-Prozent-Regel")]
    #[doc(alias = "60-Prozent-Regel")]
    #[doc(alias = "50-Prozent-Regel")]
    pub fn feed_in_cap(&self, on: Date) -> Result<Cited<FeedInCap>, Error> {
        if on < self.commissioned || on < CURRENT_51_FROM {
            return Err(Error::NoData { subject: Subject::FeedInCap, date: on });
        }
        let current = self.version() == Version::Eeg2027;
        let stands = |(declared, withdrawn): (Date, Option<Date>)| {
            on >= declared.max(EEG2027_FROM) && withdrawn.is_none_or(|day| on < day)
        };
        if self.zero_feed_in.is_some_and(stands) {
            return if current {
                cited(FeedInCap::ZERO, &[P27_9_2C, P27_3_36B])
            } else {
                cited(FeedInCap::ZERO, &[P27_100_10, P27_9_2C, P27_3_36B])
            };
        }
        if self.version() == Version::Eeg2023 {
            return self.feed_in_cap_2023(on);
        }
        if self.technology.is_solar() && (LEGACY_SOLAR_FROM..EEG2023_FROM).contains(&self.commissioned) {
            return self.legacy_solar_cap(on);
        }
        if !current {
            return Err(Error::NoData { subject: Subject::FeedInCap, date: self.key_date() });
        }
        if self.is_plug_in() {
            return cited(FeedInCap::NONE, &[P27_9_1_S3, P27_9_2_S4]);
        }

        let own = self.capacity;
        let (site, operator, group) = match self.cap_group {
            Some(g) => (g.site.max(own).get(), g.operator.max(own).get(), Some(g)),
            None => (own.get(), own.get(), None),
        };
        let second_segment =
            matches!(self.technology, Technology::Solar(Solar::Building { .. } | Solar::Garden));
        let tested = self.control_test.map(|t| match t {
            ControlTest::Pending => false,
            ControlTest::Passed(d) => on >= d,
        });
        // Remote control owed before the test under `before`, after it under Abs. 1: both
        // cited while the test is not stated, since either way it is owed.
        let remote = |before: Provision| match tested {
            Some(true) => Basis::from_slice(&[P27_9_1_NR2]),
            Some(false) => Basis::from_slice(&[before]),
            None => Basis::from_slice(&[before, P27_9_1_NR2]),
        };
        // Abs. 2b: 50 % for good, whatever the test and the marketing; beside remote control.
        let permanent = second_segment && operator >= CAP_SMALL_KW && operator < CAP_LARGE_KW;
        let fifty = match (permanent, group) {
            (true, Some(_)) => Basis::from_slice(&[P27_9_2B, P27_9_3_S5]),
            (true, None) => Basis::from_slice(&[P27_9_2B]),
            (false, _) => Basis::EMPTY,
        };
        let grouped = |basis: Basis| match group {
            Some(_) => basis.with(P27_9_3_S1),
            None => basis,
        };

        let (cap, basis) = if tested == Some(true) || site >= CAP_LARGE_KW {
            let cap = FeedInCap { share: permanent.then_some(SHARE_SECOND_SEGMENT), remote_control: true };
            (cap, fifty.extend(remote(P27_9_2_NR1)))
        } else if site >= CAP_SMALL_KW {
            // Nr. 2: lit. a remote control "und" lit. b 60 % unless direct-marketed.
            if permanent {
                (share(SHARE_SECOND_SEGMENT, true), fifty.extend(remote(P27_9_2_NR2A)))
            } else {
                let direct = self
                    .direct_marketing
                    .ok_or(Error::MissingFact { fact: Fact::DirectMarketing, basis: P27_9_2_NR2B })?;
                // Direct-marketed, the test changes nothing: not asked.
                if direct || tested.ok_or(Error::MissingFact { fact: Fact::ControlTest, basis: P27_9_2 })? {
                    (FeedInCap::REMOTE_CONTROL, remote(P27_9_2_NR2A))
                } else {
                    (
                        share(SHARE_OTHER, true),
                        Basis::from_slice(&[P27_9_2_NR2B]).extend(remote(P27_9_2_NR2A)),
                    )
                }
            }
        } else {
            // Nr. 3: a share alone, only without direct marketing; remote control after the test.
            let direct = self
                .direct_marketing
                .ok_or(Error::MissingFact { fact: Fact::DirectMarketing, basis: P27_9_2_NR3 })?;
            tested.ok_or(Error::MissingFact { fact: Fact::ControlTest, basis: P27_9_2 })?;
            match (direct, second_segment) {
                (true, _) => (FeedInCap::NONE, Basis::from_slice(&[P27_9_2_NR3])),
                (false, true) => (share(SHARE_SECOND_SEGMENT, false), Basis::from_slice(&[P27_9_2_NR3A])),
                (false, false) => (share(SHARE_OTHER, false), Basis::from_slice(&[P27_9_2_NR3B])),
            }
        };
        Ok(Cited::new(cap, grouped(basis)))
    }

    fn legacy_solar_cap(&self, on: Date) -> Result<Cited<FeedInCap>, Error> {
        let mut basis = Basis::from_slice(&[P23_100_1, P23_100_3]);
        if on >= EEG2027_FROM {
            basis = basis.with(P27_100_1);
        }
        if matches!(self.control_test, Some(ControlTest::Passed(day)) if day <= on) {
            return Ok(Cited::new(FeedInCap::REMOTE_CONTROL, basis.with(P23_9_1_NR2)));
        }
        let site = self.cap_group.map_or(self.capacity, |g| g.site.max(self.capacity)).get();
        if self.cap_group.is_some() {
            basis = basis.with(P23_100_5).with(P23_9_3_S1);
        }
        let (duty, original) = solar_duty(self.commissioned, site);
        if let Some(LegacyControl::Released(date)) = self.legacy_control {
            if !matches!(duty, SolarDuty::Choice)
                || site > LEGACY_RELEASE_KW
                || !(EEG2023_FROM..=CURRENT_51_FROM).contains(&date)
            {
                return Err(Error::InvalidRelease { date });
            }
        }
        basis = basis.with(original);
        if self.commissioned < EEG2014_FROM {
            basis = basis.with(P14_100_1);
        }
        if matches!(duty, SolarDuty::Remote)
            || (matches!(duty, SolarDuty::Choice)
                && self.legacy_control == Some(LegacyControl::RemoteControl))
        {
            if self.control_test.is_none() {
                basis = basis.with(P23_9_1_NR2);
            }
            return Ok(Cited::new(FeedInCap::REMOTE_CONTROL, basis));
        }
        if self.control_test.is_none() {
            return Err(Error::MissingFact { fact: Fact::ControlTest, basis: P23_100_3 });
        }
        if matches!(duty, SolarDuty::None) {
            return Ok(Cited::new(FeedInCap::NONE, basis));
        }
        match self.legacy_control {
            Some(LegacyControl::Limit70) => {
                Ok(Cited::new(share(SHARE_LEGACY, false), basis.with(P23_100_3_LIMIT)))
            }
            Some(LegacyControl::Released(_)) => Ok(Cited::new(FeedInCap::NONE, basis.with(P23_100_3A))),
            _ => Err(Error::MissingFact { fact: Fact::LegacyControl, basis: original }),
        }
    }

    /// § 9 EEG 2023 as amended from 2025-02-25 for plants of 2023 – 2026; kept after 2026 by
    /// § 100 Abs. 1 EEG 2027. Plants commissioned before 2025-02-25 have no 60 % (§ 100 Abs. 3b).
    fn feed_in_cap_2023(&self, on: Date) -> Result<Cited<FeedInCap>, Error> {
        let kept = |basis: Basis| if on >= EEG2027_FROM { basis.with(P27_100_1) } else { basis };
        if self.is_plug_in() {
            return Ok(Cited::new(FeedInCap::NONE, kept(Basis::from_slice(&[P23_9_1_S3, P23_9_2_S4]))));
        }
        let site = match self.cap_group {
            Some(g) => g.site.max(self.capacity).get(),
            None => self.capacity.get(),
        };
        let exempt = self.commissioned < CURRENT_51_FROM;
        let tested = self.control_test.map(|t| match t {
            ControlTest::Pending => false,
            ControlTest::Passed(d) => on >= d,
        });
        let remote = |before: Provision| match tested {
            Some(true) => Basis::from_slice(&[P23_9_1_NR2]),
            Some(false) => Basis::from_slice(&[before]),
            None => Basis::from_slice(&[before, P23_9_1_NR2]),
        };
        let marketed = |basis: Provision| {
            self.direct_marketing.ok_or(Error::MissingFact { fact: Fact::DirectMarketing, basis })
        };
        let tested_or = || tested.ok_or(Error::MissingFact { fact: Fact::ControlTest, basis: P23_9_2 });

        let (cap, basis) = if site >= CAP_LARGE_KW {
            (FeedInCap::REMOTE_CONTROL, remote(P23_9_2_NR1))
        } else if site >= CAP_SMALL_KW_2023 {
            if exempt {
                (FeedInCap::REMOTE_CONTROL, remote(P23_9_2_NR2A).with(P23_100_3B))
            } else if tested == Some(true) || marketed(P23_9_2_NR2B)? || tested_or()? {
                (FeedInCap::REMOTE_CONTROL, remote(P23_9_2_NR2A))
            } else {
                (share(SHARE_OTHER, true), Basis::from_slice(&[P23_9_2_NR2B]).extend(remote(P23_9_2_NR2A)))
            }
        } else if tested_or()? {
            (FeedInCap::REMOTE_CONTROL, Basis::from_slice(&[P23_9_1_NR2]))
        } else if exempt {
            (FeedInCap::NONE, Basis::from_slice(&[P23_9_2_NR3, P23_100_3B]))
        } else if marketed(P23_9_2_NR3)? {
            (FeedInCap::NONE, Basis::from_slice(&[P23_9_2_NR3]))
        } else {
            (share(SHARE_OTHER, false), Basis::from_slice(&[P23_9_2_NR3]))
        };
        let basis = if self.cap_group.is_some() { basis.with(P23_9_3_S1) } else { basis };
        Ok(Cited::new(cap, kept(basis)))
    }
}
