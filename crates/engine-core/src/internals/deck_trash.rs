//! Hidden members of one declared deck-trash processing.
use crate::{CardRefId, Pid};
use serde::{Deserialize, Serialize};

/// An opaque rules lifetime; its original top-relative position reveals no card face.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(bound(serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize"))]
pub struct DeckTrashMember<I: crate::IdentityFamily> {
    pub(in crate::internals) reference: I::Card,
    pub(in crate::internals) position: usize,
}

pub type DeckTrashCard = DeckTrashMember<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> DeckTrashMember<I> {
    /// Zero is the originally declared top card, even if the deck later changes.
    pub fn position(&self) -> usize {
        self.position
    }
}

/// The original members still eligible for this processing, in declared top-first order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(bound(serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize"))]
pub struct DeckTrashReceipt<I: crate::IdentityFamily> {
    pub(in crate::internals) player: Pid,
    pub(in crate::internals) cards: Vec<DeckTrashMember<I>>,
}

pub type DeckTrashBatch = DeckTrashReceipt<crate::RuntimeIdentities>;

impl<I: crate::IdentityFamily> DeckTrashReceipt<I> {
    pub fn player(&self) -> Pid {
        self.player
    }

    pub fn cards(&self) -> &[DeckTrashMember<I>] {
        &self.cards
    }
}

/// The destination explicitly granted by a deck-trash replacement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeckTrashDestination {
    Keep,
    Hand,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::internals) struct DeckTrashBatchData {
    player: Pid,
    cards: Vec<DeckTrashCardData>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct DeckTrashCardData {
    reference: CardRefId,
    position: usize,
}

impl DeckTrashBatchData {
    pub(in crate::internals) fn restore(self, _: &crate::state::GameRestore) -> DeckTrashBatch {
        DeckTrashBatch {
            player: self.player,
            cards: self
                .cards
                .into_iter()
                .map(|card| DeckTrashCard {
                    reference: card.reference,
                    position: card.position,
                })
                .collect(),
        }
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for DeckTrashMember<I>
where
    I::Instance: Copy,
    I::Card: Copy,
{
}

impl<I: crate::IdentityFamily> DeckTrashMember<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DeckTrashMember<J>, M::Error> {
        let Self {
            reference,
            position,
        } = self;
        Ok(DeckTrashMember::<J> {
            reference: mapper.card(reference)?,
            position,
        })
    }
}

impl<I: crate::IdentityFamily> DeckTrashReceipt<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<DeckTrashReceipt<J>, M::Error> {
        let Self { player, cards } = self;
        Ok(DeckTrashReceipt::<J> {
            player,
            cards: (cards)
                .into_iter()
                .map(|value| value.map_references(mapper))
                .collect::<Result<Vec<_>, M::Error>>()?,
        })
    }
}

impl DeckTrashBatchData {
    pub(in crate::internals) fn map_references<
        M: crate::internals::reference::ReferenceMapper<
                crate::RuntimeIdentities,
                crate::RuntimeIdentities,
            >,
    >(
        self,
        mapper: &mut M,
    ) -> Result<Self, M::Error> {
        let Self { player, cards } = self;
        let cards = cards
            .into_iter()
            .map(|card| {
                let DeckTrashCardData {
                    reference,
                    position,
                } = card;
                Ok(DeckTrashCardData {
                    reference: mapper.card(reference)?,
                    position,
                })
            })
            .collect::<Result<_, M::Error>>()?;
        Ok(Self { player, cards })
    }
}
