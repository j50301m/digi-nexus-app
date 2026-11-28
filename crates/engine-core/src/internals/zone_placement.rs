//! Immutable receipts for actual arrivals, including §4-21-5 deemed token arrivals.
use crate::internals::card_instance::CardArea;
use crate::internals::decision::information::KnownIdentity;
use crate::{CardId, Cause, EventEffectData, FieldZone, Iid, Pid, UnderPile, ZoneId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub enum PlacementZoneData<I: crate::IdentityFamily> {
    Outside,
    Deck(Pid),
    EggDeck(Pid),
    Hand(Pid),
    Trash(Pid),
    Security(Pid),
    Battle(Pid),
    Breeding(Pid),
    Under { owner: Pid, host: I::Instance },
    Link { owner: Pid, host: I::Instance },
    Hidden(Pid),
}

pub type PlacementZone = PlacementZoneData<crate::RuntimeIdentities>;

impl PlacementZone {
    pub(in crate::internals) fn field(owner: Pid, zone: FieldZone) -> Self {
        match zone {
            FieldZone::Battle => Self::Battle(owner),
            FieldZone::Breeding => Self::Breeding(owner),
        }
    }
    pub(in crate::internals) fn knowledge(self, face_up: bool) -> KnownIdentity {
        match self {
            Self::Battle(_) | Self::Breeding(_) | Self::Trash(_) | Self::Link { .. } => {
                KnownIdentity::PUBLIC
            }
            Self::Under { owner, .. } if !face_up => KnownIdentity::private(owner),
            Self::Under { .. } | Self::Security(_) if face_up => KnownIdentity::PUBLIC,
            Self::Hand(owner) => KnownIdentity::private(owner),
            _ => KnownIdentity::default(),
        }
    }
    pub(in crate::internals) fn area(self) -> Option<CardArea> {
        Some(match self {
            Self::Outside => return None,
            Self::Deck(p) => CardArea::Deck(p),
            Self::EggDeck(p) => CardArea::EggDeck(p),
            Self::Hand(p) => CardArea::Hand(p),
            Self::Trash(p) => CardArea::Trash(p),
            Self::Security(p) => CardArea::Security(p),
            Self::Battle(owner)
            | Self::Breeding(owner)
            | Self::Under { owner, .. }
            | Self::Link { owner, .. } => CardArea::Field(owner),
            Self::Hidden(p) => CardArea::Hidden(p),
        })
    }

    pub(in crate::internals) fn from_area(area: Option<CardArea>) -> Self {
        match area {
            None => Self::Outside,
            Some(CardArea::Deck(p)) => Self::Deck(p),
            Some(CardArea::EggDeck(p)) => Self::EggDeck(p),
            Some(CardArea::Hand(p)) => Self::Hand(p),
            Some(CardArea::Trash(p)) => Self::Trash(p),
            Some(CardArea::Security(p)) => Self::Security(p),
            Some(CardArea::Hidden(p)) => Self::Hidden(p),
            Some(CardArea::Field(owner)) => Self::Battle(owner),
        }
    }

    pub(in crate::internals) fn from_zone(zone: ZoneId, owner: Pid) -> Self {
        match zone {
            ZoneId::Deck(p) => Self::Deck(p),
            ZoneId::EggDeck(p) => Self::EggDeck(p),
            ZoneId::Hand(p) => Self::Hand(p),
            ZoneId::Trash(p) => Self::Trash(p),
            ZoneId::Security(p) => Self::Security(p),
            ZoneId::Under(host, UnderPile::Stack) => Self::Under { owner, host },
            ZoneId::Under(host, UnderPile::Links) => Self::Link { owner, host },
        }
    }
}

/// The causing effect is explicit and is never inferred from an area's final length.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub enum PlacementCauseData<I: crate::IdentityFamily> {
    Action,
    Rule,
    Effect(EventEffectData<I>),
    Deletion {
        cause: Cause,
        by: Option<EventEffectData<I>>,
    },
}

pub type PlacementCause = PlacementCauseData<crate::RuntimeIdentities>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::internals) struct PlacementDeparture {
    pub zone: PlacementZone,
    pub stored_tamer: Option<Iid>,
    pub residue: bool,
    #[serde(default)]
    pub facedown_digivolution: bool,
    pub known: KnownIdentity,
}

#[derive(Clone, Debug, PartialEq)]
pub(in crate::internals) struct RawPlacement {
    pub card: CardId,
    pub from: PlacementDeparture,
    pub to: PlacementZone,
    pub deemed: bool,
    pub known: KnownIdentity,
    pub has_information: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub(in crate::internals) struct CardPlacementFactsData<I: crate::IdentityFamily> {
    card: CardId,
    from: PlacementZoneData<I>,
    to: PlacementZoneData<I>,
    deemed: bool,
    known: KnownIdentity,
    has_information: bool,
    cause: PlacementCauseData<I>,
    stored_tamer: Option<I::Instance>,
    #[serde(default)]
    facedown_digivolution: bool,
}

pub(in crate::internals) type CardPlacementData = CardPlacementFactsData<crate::RuntimeIdentities>;

/// Card programs may inspect a receipt; only a lifecycle transition or complete save creates it.
#[derive(Clone, Serialize)]
#[serde(transparent)]
#[serde(bound(serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize"))]
pub struct CardPlacementReceipt<I: crate::IdentityFamily>(CardPlacementFactsData<I>);

pub type CardPlacement = CardPlacementReceipt<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> std::fmt::Debug for CardPlacementReceipt<I> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if I::RUNTIME {
            formatter
                .debug_tuple("CardPlacementReceipt")
                .field(&self.0)
                .finish()
        } else {
            formatter.write_str("CardPlacementReceipt(..)")
        }
    }
}

impl<I: crate::IdentityFamily> PartialEq for CardPlacementReceipt<I> {
    fn eq(&self, other: &Self) -> bool {
        if I::RUNTIME {
            self.0 == other.0
        } else {
            self.0.from == other.0.from
                && self.0.to == other.0.to
                && self.0.deemed == other.0.deemed
                && self.0.stored_tamer == other.0.stored_tamer
                && self.0.facedown_digivolution == other.0.facedown_digivolution
        }
    }
}

impl<I: crate::IdentityFamily> CardPlacementReceipt<I> {
    pub fn card<'a>(
        &self,
        board: impl crate::ScopedBoardRead<'a, Identities = I>,
        registry: impl crate::RegistryRead<'a>,
    ) -> Option<crate::LiveCard<'static>> {
        let board = crate::state::read_scoped_board(board);
        if !self.0.has_information {
            return None;
        }
        if board
            .probe_reads()
            .is_some_and(|reads| reads.blocks_known_identity(self.0.known, board.viewer()))
            || !self.0.known.visible_to(board.viewer())
        {
            return None;
        }
        registry.read_registry().get(&self.0.card)
    }

    pub fn from(&self) -> PlacementZoneData<I> {
        self.0.from.clone()
    }

    pub fn to(&self) -> PlacementZoneData<I> {
        self.0.to.clone()
    }

    pub fn deemed(&self) -> bool {
        self.0.deemed
    }

    pub fn cause(&self) -> &PlacementCauseData<I> {
        &self.0.cause
    }

    pub fn by_effect(&self) -> Option<&EventEffectData<I>> {
        match &self.0.cause {
            PlacementCauseData::Effect(by) => Some(by),
            PlacementCauseData::Deletion { cause, by } if cause.is_effect() => by.as_ref(),
            _ => None,
        }
    }

    pub fn returned_from_trash(&self, player: Pid) -> bool {
        self.from() == PlacementZoneData::Trash(player)
            && self.to() == PlacementZoneData::Deck(player)
    }

    pub fn increases_deck_by(&self, player: Pid) -> bool {
        !self.deemed()
            && matches!(self.to(), PlacementZoneData::Deck(_))
            && self.by_effect().is_some_and(|by| by.controller == player)
    }

    /// The original source was face down under a field Digimon and was actually effect-trashed.
    pub fn trashed_facedown_digivolution(&self) -> Option<(I::Instance, Pid)> {
        self.by_effect()?;
        if !self.0.facedown_digivolution || self.deemed() {
            return None;
        }
        match (self.from(), self.to()) {
            (PlacementZoneData::Under { owner, host }, PlacementZoneData::Trash(player))
                if owner == player =>
            {
                Some((host, owner))
            }
            _ => None,
        }
    }

    pub fn trashed_under_tamer(&self) -> Option<(I::Instance, Pid)> {
        self.by_effect()?;
        match (self.0.stored_tamer.clone(), self.to(), self.from()) {
            (Some(host), PlacementZoneData::Trash(_), PlacementZoneData::Under { owner, .. }) => {
                Some((host, owner))
            }
            _ => None,
        }
    }
}

impl CardPlacement {
    pub(in crate::internals) fn finish(raw: RawPlacement, cause: PlacementCause) -> Self {
        let residue = raw.from.residue && matches!(raw.to, PlacementZone::Trash(_));
        Self(CardPlacementData {
            card: raw.card,
            from: raw.from.zone,
            to: raw.to,
            deemed: raw.deemed,
            known: raw.known,
            has_information: raw.has_information,
            cause: if residue { PlacementCause::Rule } else { cause },
            stored_tamer: if residue { None } else { raw.from.stored_tamer },
            facedown_digivolution: !residue && raw.from.facedown_digivolution,
        })
    }

    pub(in crate::internals) fn restore(
        data: CardPlacementData,
        _: &crate::state::GameRestore,
    ) -> Self {
        Self(data)
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for PlacementZoneData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
{
}

impl<I: crate::IdentityFamily> PlacementZoneData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<PlacementZoneData<J>, M::Error> {
        Ok(match self {
            Self::Outside => PlacementZoneData::Outside,
            Self::Deck(field0) => PlacementZoneData::Deck(field0),
            Self::EggDeck(field0) => PlacementZoneData::EggDeck(field0),
            Self::Hand(field0) => PlacementZoneData::Hand(field0),
            Self::Trash(field0) => PlacementZoneData::Trash(field0),
            Self::Security(field0) => PlacementZoneData::Security(field0),
            Self::Battle(field0) => PlacementZoneData::Battle(field0),
            Self::Breeding(field0) => PlacementZoneData::Breeding(field0),
            Self::Under { owner, host } => PlacementZoneData::Under {
                owner,
                host: mapper.instance(host)?,
            },
            Self::Link { owner, host } => PlacementZoneData::Link {
                owner,
                host: mapper.instance(host)?,
            },
            Self::Hidden(field0) => PlacementZoneData::Hidden(field0),
        })
    }
}

impl<I: crate::IdentityFamily> PlacementCauseData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<PlacementCauseData<J>, M::Error> {
        Ok(match self {
            Self::Action => PlacementCauseData::Action,
            Self::Rule => PlacementCauseData::Rule,
            Self::Effect(field0) => PlacementCauseData::Effect((field0).map_references(mapper)?),
            Self::Deletion { cause, by } => PlacementCauseData::Deletion {
                cause,
                by: (by).map(|value| value.map_references(mapper)).transpose()?,
            },
        })
    }
}

impl<I: crate::IdentityFamily> CardPlacementFactsData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<CardPlacementFactsData<J>, M::Error> {
        let Self {
            card,
            from,
            to,
            deemed,
            known,
            has_information,
            cause,
            stored_tamer,
            facedown_digivolution,
        } = self;
        Ok(CardPlacementFactsData::<J> {
            card,
            from: (from).map_references(mapper)?,
            to: (to).map_references(mapper)?,
            deemed,
            known,
            has_information,
            facedown_digivolution,
            cause: (cause).map_references(mapper)?,
            stored_tamer: (stored_tamer)
                .map(|value| mapper.instance(value))
                .transpose()?,
        })
    }
}

impl<I: crate::IdentityFamily> CardPlacementReceipt<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<CardPlacementReceipt<J>, M::Error> {
        let Self(field0) = self;
        Ok(CardPlacementReceipt::<J>((field0).map_references(mapper)?))
    }
}

impl crate::internals::loop_references::LoopReferences for PlacementDeparture {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            zone,
            stored_tamer,
            residue: _,
            facedown_digivolution: _,
            known: _,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(zone, mapper)?;
        if let Some(id) = stored_tamer {
            *id = mapper.instance(*id)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod opaque_receipt_tests {
    use super::*;
    use crate::internals::reference::{ExposeReferences, exposed};
    use crate::state::ProbeReads;
    use crate::{Board, CardBoard, CardDef, Game, Registry};

    #[test]
    fn opaque_placement_reads_preserve_viewer_and_speculative_stop() {
        static CARD: CardDef = CardDef {
            number: "RECEIPT",
            ..CardDef::EMPTY
        };
        let game = Game::new();
        let registry = Registry::new(vec![&CARD]);
        for has_information in [false, true] {
            let receipt = CardPlacement::finish(
                RawPlacement {
                    card: CARD.number.into(),
                    from: PlacementDeparture {
                        zone: PlacementZone::Hand(1),
                        stored_tamer: None,
                        residue: false,
                        facedown_digivolution: false,
                        known: KnownIdentity::private(1),
                    },
                    to: PlacementZone::Hidden(1),
                    deemed: false,
                    known: KnownIdentity::private(1),
                    has_information,
                },
                PlacementCause::Action,
            );
            let card_receipt = exposed(
                receipt
                    .clone()
                    .map_references(&mut ExposeReferences::new(&game)),
            );
            for viewer in [0, 1] {
                let reads = ProbeReads::new(viewer, 0, 0, true);
                let board = Board::full(&game, viewer).with_probe_reads(Some(&reads));
                let card = card_receipt.card(CardBoard::from_runtime(board), &registry);
                assert_eq!(card.is_some(), has_information && viewer == 1);
                assert_eq!(reads.stopped.get(), has_information && viewer == 0);
                assert_eq!(reads.before_answer.get(), has_information && viewer == 0);
                let runtime_reads = ProbeReads::new(viewer, 0, 0, true);
                let runtime_board =
                    Board::full(&game, viewer).with_probe_reads(Some(&runtime_reads));
                assert_eq!(
                    receipt.card(runtime_board, &registry).is_some(),
                    card.is_some()
                );
                assert_eq!(runtime_reads.stopped.get(), reads.stopped.get());
            }
        }
    }
}
