use super::*;

/// Current card information, distinct from a discount applied only when paying.
#[derive(Clone, Copy)]
pub enum OptionCost {
    Hand(fn(&PersistentCtx) -> i32),
    Everywhere(fn(&PersistentCtx) -> i32),
}

/// Only a board reader can supply the owner and area for a current-cost question.
pub struct OptionCostQuery<'a> {
    board: Board<'a>,
    registry: &'a Registry,
    owner: Pid,
    zone: CardZone,
}

impl<'a> OptionCostQuery<'a> {
    pub(in crate::internals) fn new(
        board: Board<'a>,
        registry: &'a Registry,
        owner: Pid,
        zone: CardZone,
    ) -> Self {
        Self {
            board,
            registry,
            owner,
            zone,
        }
    }

    pub(in crate::internals) fn answer(self, def: &CardDef) -> CardNumber<i32> {
        if self.owner > 1 || (self.zone == CardZone::Battle && def.dual.is_some()) {
            return CardNumber::ABSENT;
        }
        let printed = def.printed_use_cost();
        if !printed.exists() {
            return printed;
        }
        let compute = match def.option_cost {
            Some(OptionCost::Everywhere(compute)) => Some(compute),
            Some(OptionCost::Hand(compute)) if self.zone == CardZone::Hand => Some(compute),
            _ => None,
        };
        compute.map_or(printed, |compute| {
            let context = PersistentCtx::on_board(
                self.board.for_viewer(self.owner),
                self.registry,
                Iid::MAX,
                self.owner,
            );
            CardNumber::new(compute(&context).max(0))
        })
    }
}

/// Frozen after immediate processing, before payment and Main resolution; later board changes cannot rewrite the use.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionUseFacts {
    cost: Option<i32>,
}

impl OptionUseFacts {
    pub(in crate::internals) fn new(cost: CardNumber<i32>) -> Self {
        Self { cost: cost.raw() }
    }

    pub fn use_cost(&self) -> CardNumber<i32> {
        CardNumber::from_option(self.cost)
    }
}
