//! The [`crate::action_costs`] preview arm: what each legal [`Action`] would pay, derived
//! from the SAME `Reader` cost functions the `Sim` executors call — one source of truth,
//! so the preview can never drift from what `pay_cost` receives. Read-only.

use super::*;
use crate::ActionCost;

impl Reader<'_> {
    /// The cost preview for one [`Action`] — see [`ActionCost`] for the min/max semantics.
    /// `None` = the action pays no memory cost (attack / pass / phase advance / `[Main]`
    /// activations — §6-5-1 Pass repositions the marker but that is not a cost, and Pass
    /// is never a spatial gesture) or the cost is underivable (out-of-range indices,
    /// mirroring the executors' no-op stance). Exhaustive on purpose: a new cost-bearing
    /// `Action` variant must consciously declare its preview here.
    pub(crate) fn action_cost(&self, action: &Action) -> Option<ActionCost> {
        match action {
            Action::PlayFromHand { player, idx } => {
                let card = self.game.players.get(*player)?.hand.get(*idx)?;
                // A card with no play cost pays nothing; the PREVIEW has to show a number, so it
                // shows 0 — the payment path itself pays nothing at all (ruling 57 invariant B).
                Some(ActionCost::exact(
                    self.effective_play_cost(*player, card).unwrap_or(0),
                ))
            }
            Action::UseOption { player, hand_idx } => {
                let (_, use_cost) = self.use_option_plan(*player, *hand_idx)?;
                let card = self.game.players.get(*player)?.hand.get(*hand_idx)?;
                // §9-1-9: the executor subtracts the card's own `play_cost_mods` from the
                // use cost (`Sim::use_option`) — mirror it here, floored at 0 (§1-3-9).
                // (362-04): deliberately NO `play_cost_mods` FLD record from this read
                // (or the play arm above) — this is price ENUMERATION, and a record here would
                // hand a card field coverage for sitting in a hand.
                let cost = (use_cost - self.card_cost_mod_reduction(*player, card)).max(0);
                Some(ActionCost::exact(cost))
            }
            Action::Digivolve {
                player,
                hand_idx,
                target,
            } => {
                // §8-1-2-1: several satisfied lines with distinct costs → the executor asks
                // the player which to pay, so the preview is the range over the lines.
                let costs = super::digivolve::line_costs(&self.digivolve_costs(
                    *player,
                    *hand_idx,
                    *target,
                    crate::sim::LineQuery::PLAIN,
                ));
                Some(ActionCost {
                    min: *costs.iter().min()?,
                    max: *costs.iter().max()?,
                })
            }
            Action::DnaDigivolve {
                player,
                hand_idx,
                sources,
            } => {
                let cost = self.dna_cost(*player, *hand_idx, *sources)?;
                Some(ActionCost::exact(
                    self.digivolve_action_price(*player, sources, *hand_idx, cost),
                ))
            }
            Action::BurstDigivolve {
                player,
                hand_idx,
                target,
                tamer,
            } => {
                let cost = self.burst_cost(*player, *hand_idx, *target, *tamer)?;
                Some(ActionCost::exact(self.digivolve_action_price(
                    *player,
                    &[*target],
                    *hand_idx,
                    cost,
                )))
            }
            Action::AppFusion {
                player,
                hand_idx,
                target,
                link_from,
            } => {
                let (cost, _) = self.app_fusion_plan(*player, *hand_idx, *target, *link_from)?;
                Some(ActionCost::exact(self.digivolve_action_price(
                    *player,
                    &[*target],
                    *hand_idx,
                    cost,
                )))
            }
            Action::Link {
                player,
                source,
                target,
            } => {
                let cost = self.link_plan(*player, *source, *target)?;
                Some(ActionCost::exact(cost.max(0)))
            }
            Action::DigiXros {
                player,
                hand_idx,
                materials,
            } => {
                let card = self.game.players.get(*player)?.hand.get(*hand_idx)?;
                let def = self.registry.get(card)?;
                // Materials are collected interactively AFTER initiation, so the
                // offered template carries none: the cost is a range over how many the player
                // will place — §7-2-2-4 at least 1, at most the line's total slot capacity
                // (an upper bound; the board may hold fewer candidates). An echoed action
                // that already carries materials previews its exact count.
                def.digixros
                    .iter()
                    .map(|req| {
                        let (most, fewest) = if materials.is_empty() {
                            let cap: usize = req.materials.iter().map(|s| s.max as usize).sum();
                            (cap.max(1), 1)
                        } else {
                            (materials.len(), materials.len())
                        };
                        // A card with no play cost costs nothing to DigiXros — the preview shows
                        // 0 because a UI number has to be a number, while the executor pays
                        // nothing at all (ruling 57: absence, not zero).
                        ActionCost {
                            min: self
                                .special_play_cost(
                                    *player,
                                    card,
                                    Payment::FULL,
                                    req.cost_reduction.saturating_mul(most as i32),
                                )
                                .unwrap_or(0),
                            max: self
                                .special_play_cost(
                                    *player,
                                    card,
                                    Payment::FULL,
                                    req.cost_reduction.saturating_mul(fewest as i32),
                                )
                                .unwrap_or(0),
                        }
                    })
                    .reduce(|a, b| ActionCost {
                        min: a.min.min(b.min),
                        max: a.max.max(b.max),
                    })
            }
            Action::Assembly {
                player, hand_idx, ..
            } => {
                let card = self.game.players.get(*player)?.hand.get(*hand_idx)?;
                let def = self.registry.get(card)?;
                let req = def.assembly.as_ref()?;
                Some(ActionCost::exact(
                    self.special_play_cost(*player, card, Payment::FULL, req.discount)
                        .unwrap_or(0),
                ))
            }
            Action::ActivateMain { .. }
            | Action::ActivateHandMain { .. }
            | Action::ActivateTrashMain { .. }
            | Action::Attack { .. }
            | Action::AdvancePhase
            | Action::Pass
            | Action::OpenTurn => None,
        }
    }

    /// The previewed price of a digivolve-shaped action whose into-card sits at
    /// `hand_idx`, through the SAME [`Reader::digivolve_price`] its executor pays with. These three
    /// actions used to preview via the flat ＜Delay＞ deduction alone, which matched their executors
    /// only while those executors also saw nothing else. Widening the executors to every declarative
    /// reduction without widening the preview would quote the player the undiscounted price and then
    /// charge less — the standard §8-1 arm never had that gap because its `digivolve_costs` already
    /// prices through the shared answer.
    ///
    /// Falls back to `base` when the hand card is unknown, exactly as the executors do.
    fn digivolve_action_price(
        &self,
        player: Pid,
        sources: &[Iid],
        hand_idx: usize,
        base: i32,
    ) -> i32 {
        self.game
            .players
            .get(player)
            .and_then(|p| p.hand.get(hand_idx))
            .and_then(|c| self.registry.get(c))
            .map_or(base, |into| {
                self.digivolve_price(player, DigivolveOrigin::Hand, sources, &[], into, base)
                    .cost
            })
    }
}

#[cfg(test)]
mod tests {
    //! Each preview is pinned against the EXECUTED memory delta where the action commits
    //! deterministically (play / option / discounted digivolve) — reverting a preview arm
    //! to printed costs, or an executor away from the shared formula, fails these.
    use crate::*;

    const fn dgm(number: &'static str, level: u8, cost: i32) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(cost),
            ..CardDef::EMPTY
        }
    }

    fn stack(iid: Iid, card: &str) -> Instance {
        Instance {
            iid,
            stack: vec![StackCard::up((card.to_string()).into())],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        }
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].deck = vec!["S85FILL".into(); 6];
        g.players[1].deck = vec!["S85FILL".into(); 6];
        g
    }

    static FILL: CardDef = dgm("S85FILL", 2, 1);
    static BASE: CardDef = dgm("S85BASE", 3, 3);
    static UP: CardDef = CardDef {
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..dgm("S85UP", 4, 6)
    };
    // Two satisfied lines with DISTINCT costs → the executor prompts, the preview ranges.
    static UP2: CardDef = CardDef {
        digivolve: &[
            DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            },
            DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 5,
                ..DigivolveReq::EMPTY
            },
        ],
        ..dgm("S85UP2", 4, 6)
    };
    static OPT: CardDef = CardDef {
        number: "S85OPT",
        name: "S85OPT",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Cards with an always-on play-cost reduction — pin that the PREVIEW folds
    // `play_cost_mods` (not the printed cost), for both the play and option-use arms.
    static MODDED: CardDef = CardDef {
        play_cost_mods: &[PlayCostMod { reduction: |_| 1 }],
        ..dgm("S85MOD", 3, 3)
    };
    static OPTMOD: CardDef = CardDef {
        number: "S85OPTM",
        name: "S85OPTM",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        play_cost_mods: &[PlayCostMod { reduction: |_| 1 }],
        ..CardDef::EMPTY
    };
    static XROS: CardDef = CardDef {
        play_cost: CardNumber::new(6),
        digixros: &[XrosReq {
            materials: &[
                XrosMaterialSpec {
                    name: crate::NameRequirement::Exact(&["S85FILL"]),
                    ..XrosMaterialSpec::EMPTY
                },
                XrosMaterialSpec {
                    name: crate::NameRequirement::Exact(&["S85BASE"]),
                    ..XrosMaterialSpec::EMPTY
                },
            ],
            cost_reduction: 2,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..dgm("S85XROS", 5, 6)
    };
    static ASM: CardDef = CardDef {
        play_cost: CardNumber::new(6),
        assembly: Some(AssemblyReq {
            discount: 4,
            materials: AssemblyMaterials::Slots(&[AssemblySlot {
                level: None,
                is: |d| d.definition().number == "S85FILL",
                count: 2,
            }]),
            distinct_names: false,
        }),
        ..dgm("S85ASM", 5, 6)
    };
    static DNA: CardDef = CardDef {
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            cost: 4,
        }],
        ..dgm("S85DNA", 4, 9)
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &FILL, &BASE, &UP, &UP2, &OPT, &MODDED, &OPTMOD, &XROS, &ASM, &DNA,
        ])
    }

    fn preview(g: &Game, reg: &Registry, a: &Action) -> Option<ActionCost> {
        action_costs(g, reg, std::slice::from_ref(a))
            .expect("board query settles")
            .first()
            .copied()
            .flatten()
    }

    #[test]
    fn costs_align_with_legal_actions_and_free_actions_are_none() {
        let reg = reg();
        let mut g = main_game();
        g.players[0].hand = vec!["S85BASE".into()];
        g.players[0].battle.push(stack(1, "S85FILL"));
        g.players[1].battle.push(stack(2, "S85FILL"));
        g.players[1].battle[0].suspended = true;
        let actions = legal_actions(&g, &reg).expect("board query settles");
        let costs = action_costs(&g, &reg, &actions).expect("board query settles");
        assert_eq!(actions.len(), costs.len(), "index-aligned by construction");
        for (a, c) in actions.iter().zip(&costs) {
            match a {
                Action::PlayFromHand { .. } => {
                    assert_eq!(*c, Some(ActionCost { min: 3, max: 3 }), "printed cost 3")
                }
                Action::Attack { .. } | Action::AdvancePhase | Action::Pass => {
                    assert_eq!(*c, None, "cost-free action previews None: {a:?}")
                }
                _ => {}
            }
        }
    }

    #[test]
    fn play_preview_matches_the_executed_memory_delta() {
        let reg = reg();
        let mut g = main_game();
        g.players[0].hand = vec!["S85BASE".into()];
        let a = Action::PlayFromHand { player: 0, idx: 0 };
        let cost = preview(&g, &reg, &a).expect("a play has a cost");
        assert_eq!(cost, ActionCost { min: 3, max: 3 });
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(a), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            10 - cost.min,
            "executor paid exactly the previewed cost"
        );
    }

    #[test]
    fn use_option_preview_matches_the_executed_memory_delta() {
        let reg = reg();
        let mut g = main_game();
        g.players[0].hand = vec!["S85OPT".into()];
        // §4-22 colour requirement: a red field card lets the red Option be used.
        g.players[0].battle.push(stack(1, "S85FILL"));
        let a = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        let cost = preview(&g, &reg, &a).expect("an option use has a cost");
        assert_eq!(cost, ActionCost { min: 2, max: 2 });
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(a), StepResult::Idle);
        assert_eq!(e.committed().memory, 10 - cost.min);
    }

    // The preview must fold `play_cost_mods` (§7-1-3) — reverting the play arm to the
    // printed cost (or dropping `card_cost_mod_reduction` from the option arm, §9-1-9)
    // fails these two against the executed delta.
    #[test]
    fn play_preview_folds_play_cost_mods() {
        let reg = reg();
        let mut g = main_game();
        g.players[0].hand = vec!["S85MOD".into()];
        let a = Action::PlayFromHand { player: 0, idx: 0 };
        let cost = preview(&g, &reg, &a).expect("a play has a cost");
        assert_eq!(cost, ActionCost { min: 2, max: 2 }, "printed 3 − mods 1");
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(a), StepResult::Idle);
        assert_eq!(e.committed().memory, 10 - cost.min);
    }

    #[test]
    fn use_option_preview_folds_play_cost_mods() {
        let reg = reg();
        let mut g = main_game();
        g.players[0].hand = vec!["S85OPTM".into()];
        g.players[0].battle.push(stack(1, "S85FILL")); // §4-22 colour requirement
        let a = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        let cost = preview(&g, &reg, &a).expect("an option use has a cost");
        assert_eq!(cost, ActionCost { min: 2, max: 2 }, "printed 3 − mods 1");
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(a), StepResult::Idle);
        assert_eq!(e.committed().memory, 10 - cost.min);
    }

    // The standard digivolve folds the A8 ＜Delay＞ one-shot discount inside
    // `digivolve_costs` — the preview must show the discounted cost the executor pays.
    #[test]
    fn digivolve_preview_folds_the_one_shot_discount_and_matches_execution() {
        let reg = reg();
        let mut g = main_game();
        g.players[0].battle.push(stack(1, "S85BASE"));
        g.players[0].hand = vec!["S85UP".into()];
        g.next_digivolve_discount = 1;
        let a = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        let cost = preview(&g, &reg, &a).expect("a digivolve has a cost");
        assert_eq!(
            cost,
            ActionCost { min: 1, max: 1 },
            "printed 2 − discount 1"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(a), StepResult::Idle);
        assert_eq!(e.committed().memory, 10 - cost.min);
    }

    #[test]
    fn multi_line_digivolve_previews_a_min_max_range() {
        let reg = reg();
        let mut g = main_game();
        g.players[0].battle.push(stack(1, "S85BASE"));
        g.players[0].hand = vec!["S85UP2".into()];
        let a = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert_eq!(
            preview(&g, &reg, &a),
            Some(ActionCost { min: 2, max: 5 }),
            "two satisfied lines → the player will choose between 2 and 5"
        );
    }

    #[test]
    fn dna_preview_folds_the_one_shot_discount() {
        let reg = reg();
        let mut g = main_game();
        g.players[0].battle.push(stack(1, "S85BASE"));
        g.players[0].battle.push(stack(2, "S85BASE"));
        g.players[0].hand = vec!["S85DNA".into()];
        g.next_digivolve_discount = 1;
        let a = Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        };
        assert_eq!(
            preview(&g, &reg, &a),
            Some(ActionCost { min: 3, max: 3 }),
            "DnaReq cost 4 − one-shot discount 1 (the shared `Reader::digivolve_price`)"
        );
    }

    // The initiation template has no materials yet: the preview is the §7-2-2-1 range from
    // "1 material placed" (max cost) to "every slot filled" (min cost).
    #[test]
    fn digixros_template_previews_the_material_range() {
        let reg = reg();
        let mut g = main_game();
        g.players[0].hand = vec!["S85XROS".into()];
        g.players[0].battle.push(stack(1, "S85FILL"));
        let a = Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: Vec::new(),
        };
        assert_eq!(
            preview(&g, &reg, &a),
            Some(ActionCost { min: 2, max: 4 }),
            "base 6: −2×2 slots = 2 … −2×1 material = 4"
        );
    }

    #[test]
    fn assembly_preview_applies_the_flat_discount() {
        let reg = reg();
        let mut g = main_game();
        g.players[0].hand = vec!["S85ASM".into()];
        g.players[0].trash = vec!["S85FILL".into(), "S85FILL".into()];
        let a = Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: Vec::new(),
        };
        assert_eq!(
            preview(&g, &reg, &a),
            Some(ActionCost { min: 2, max: 2 }),
            "base 6 − flat discount 4"
        );
    }

    #[test]
    fn out_of_range_indices_preview_none_without_panicking() {
        let reg = reg();
        let g = main_game();
        for a in [
            Action::PlayFromHand { player: 0, idx: 99 },
            Action::PlayFromHand { player: 9, idx: 0 },
            Action::UseOption {
                player: 0,
                hand_idx: 99,
            },
            Action::Digivolve {
                player: 0,
                hand_idx: 99,
                target: 999,
            },
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 99,
                sources: [998, 999],
            },
            Action::DigiXros {
                player: 0,
                hand_idx: 99,
                materials: Vec::new(),
            },
            Action::Assembly {
                player: 0,
                hand_idx: 99,
                trash_indices: Vec::new(),
            },
        ] {
            assert_eq!(
                preview(&g, &reg, &a),
                None,
                "no-op action previews None: {a:?}"
            );
        }
    }
}
