use super::*;

/// A physical zone or the pending materials of a play.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MoveDestination {
    Zone(ZoneId),
    PlayMaterial,
}

pub(super) struct BattleMove {
    pub card: CardInstance,
    pub requested: MoveDestination,
    /// None means the card left the game.
    pub destination: Option<MoveDestination>,
}

impl BattleMove {
    /// §15-1-9: token removal and Digi-Egg redirection still fulfill a placement condition.
    pub(super) fn fulfills(&self) -> bool {
        self.destination == Some(self.requested)
            || matches!(
                self.destination,
                None | Some(MoveDestination::Zone(ZoneId::EggDeck(_)))
            )
    }
}

impl<'a> Sim<'a> {
    /// Resolve a non-deletion leave before any card is detached.
    pub(super) fn prepare_battle_move(
        &mut self,
        iid: Iid,
        by_player: Option<Pid>,
        kind: LeaveKind,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        Ok(self
            .prepare_battle_moves(&[iid], by_player, kind, generation)?
            .contains(&iid))
    }

    pub(super) fn prepare_battle_moves(
        &mut self,
        targets: &[Iid],
        by_player: Option<Pid>,
        kind: LeaveKind,
        generation: u32,
    ) -> Result<Vec<Iid>, NeedDecision> {
        let mut allowed = Vec::new();
        for &iid in targets {
            if !allowed.contains(&iid) && self.battle_move_allowed(iid)? {
                allowed.push(iid);
            }
        }
        let prevented = self.prevent_leaves(&allowed, None, by_player, false, kind, generation)?;
        if self.game.result.is_some() {
            return Ok(Vec::new());
        }
        let mut ready = Vec::new();
        for (iid, prevented) in allowed.into_iter().zip(prevented) {
            if prevented {
                self.refuse(Some(iid), FailReason::Prevented);
            } else if self.battle_move_allowed(iid)? {
                ready.push(iid);
            }
        }
        Ok(ready)
    }

    pub(super) fn battle_move_allowed(&mut self, iid: Iid) -> Result<bool, NeedDecision> {
        if self.find_instance(iid).is_none() {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        }
        if self.read_query(|r| {
            r.collect_modifiers(iid)
                .contains(&Modifier::Immune(Immunity::NonDeletionLeave))
        })? {
            self.refuse(Some(iid), FailReason::Immune);
            return Ok(false);
        }
        Ok(true)
    }

    pub(super) fn take_battle_material(
        &mut self,
        iid: Iid,
        by_player: Option<Pid>,
        generation: u32,
    ) -> Result<Option<BattleMove>, NeedDecision> {
        if !self.prepare_battle_move(iid, by_player, LeaveKind::PlacedUnderCard, generation)? {
            return Ok(None);
        }
        Ok(self
            .commit_battle_materials(&[iid], by_player, generation)?
            .pop()
            .map(|(_, moved)| moved))
    }

    pub(super) fn commit_battle_materials(
        &mut self,
        targets: &[Iid],
        by_player: Option<Pid>,
        generation: u32,
    ) -> Result<Vec<(Iid, BattleMove)>, NeedDecision> {
        let mut departures = Vec::new();
        for &iid in targets {
            if !departures.iter().any(|d: &Departure| d.iid == iid)
                && self.battle_move_allowed(iid)?
            {
                departures.push(Departure {
                    iid,
                    by_player,
                    battle: false,
                    kind: LeaveKind::PlacedUnderCard,
                    facts: self.capture_card_at_event(iid)?,
                });
            }
        }
        departures.sort_by_key(|d| d.facts.as_ref().is_none_or(|f| f.owner != self.game.turn));
        self.atomic_step(|sim| {
            let mut moved = Vec::new();
            let mut members = Vec::new();
            for departure in departures {
                if let Some(material) = sim.detach_battle_material(departure.iid)? {
                    moved.push((departure.iid, material));
                    members.push(departure);
                }
            }
            if !members.is_empty() {
                sim.emit_trigger(Event::LeftBattle { members }, generation)?;
            }
            Ok(moved)
        })
    }

    fn detach_battle_material(&mut self, iid: Iid) -> Result<Option<BattleMove>, NeedDecision> {
        let Some((p, ix)) = self.find_instance(iid) else {
            return Ok(None);
        };
        let mut inst = self.remove_battle_instance(p, ix, PileExit::Disclose)?;
        let mut stack = std::mem::take(&mut inst.stack);
        let Some(top) = stack.pop() else {
            return Ok(None);
        };
        self.trash_left_under_cards(p, stack.into_iter().map(|c| c.card).collect(), inst.links);
        let destination = (!self.registry.get(&top.card).is_some_and(|d| d.token))
            .then_some(MoveDestination::PlayMaterial);
        Ok(Some(BattleMove {
            card: top.card,
            requested: MoveDestination::PlayMaterial,
            destination,
        }))
    }

    /// Capture immediately before mutation; publish only the committed departure.
    pub(super) fn commit_battle_move(
        &mut self,
        iid: Iid,
        by_player: Option<Pid>,
        kind: LeaveKind,
        generation: u32,
        commit: impl FnOnce(&mut Self) -> Result<Option<BattleMove>, NeedDecision>,
    ) -> Result<Option<BattleMove>, NeedDecision> {
        self.atomic_step(|sim| {
            if !sim.battle_move_allowed(iid)? {
                return Ok(None);
            }
            let facts = sim.capture_card_at_event(iid)?;
            if sim
                .find_instance(iid)
                .is_none_or(|(p, ix)| sim.game.players[p].battle[ix].stack.is_empty())
            {
                sim.refuse(Some(iid), FailReason::Gone);
                return Ok(None);
            }
            let result = commit(sim)?;
            if result.is_some() {
                sim.emit_trigger(
                    Event::LeftBattle {
                        members: vec![Departure {
                            iid,
                            by_player,
                            battle: false,
                            kind,
                            facts,
                        }],
                    },
                    generation,
                )?;
            }
            Ok(result)
        })
    }
}
