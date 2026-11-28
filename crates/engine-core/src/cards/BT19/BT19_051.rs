//! BT19-051 AtlurBallistamon（アトラーバリスタモン） — Green/Black Digimon / Lv.5 / DP 7000 / play 7 /
//!   digivolve Green/Black 4 from Lv.4 / Ultimate / Vaccine / [Machine]/[Xros Heart].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Xros Heart] trait: Cost 3
//!         This card is also treated as [Ballistamon] for DigiXros.
//!         [On Play] [When Digivolving] Until the end of your opponent's turn, 1 of your Digimon can't
//!           be returned to hands or decks by your opponent's effects and gets +3000 DP.
//!         [On Deletion] You may place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from
//!           your hand or trash under any of your Tamers.
//! Inherited: [Opponent's Turn] This Digimon with the [Xros Heart] trait gains ＜Blocker＞.
//! Security: (none)
//! Q&A: Q3105 — asked whether BT10-013 [Shoutmon X5]'s ＜Material Save 3＞ (its DigiXros
//!   requirements name [Ballistamon]) may place this card under a Tamer. Verbatim answer: "No, you
//!   can't. This card is only treated as [Ballistamon] for a DigiXros."

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_051::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_051::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_051::PLACE_TAMER;
use crate::decision::prompt::catalog::bt19_051::PROTECT_PROMPT;

/// `[On Play]`/`[When Digivolving]`: protect + buff 1 of your Digimon until the opponent's turn ends.
fn protect_and_buff(ctx: &Ctx) -> RunResult {
    let dur = until_their_turn_end(ctx);
    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PROTECT_PROMPT)? {
        Some(iid) => Ok(Outcome::Sequence(vec![
            Op::GrantImmunity {
                targets: vec![iid.clone()],
                immunity: Immunity::ReturnByOpponentEffects,
                duration: dur.clone(),
            },
            Op::ModifyDp {
                iid,
                delta: 3000,
                duration: dur,
            },
        ])),
        None => Ok(Outcome::Nothing),
    }
}

/// "a Digimon card with the [Xros Heart] or [Blue Flare] trait".
fn xros_heart_or_blue_flare(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt19_051::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt19_051::TRAIT_EXACT_2.matches(&d))
}

/// `[On Deletion]`: optionally place 1 [Xros Heart]/[Blue Flare] Digimon from hand or trash under a Tamer.
fn on_deletion_place_under(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(xros_heart_or_blue_flare) {
            cands.push((Zone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(xros_heart_or_blue_flare) {
            cands.push((Zone::Trash, i, c.clone()));
        }
    }
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if cands.is_empty() || tamers.is_empty() {
        return Ok(Outcome::Nothing); // nothing to place / nowhere to place
    }
    // "you may" — labeled yes/no gate, then a mandatory pick.
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones = cands
            .iter()
            .map(|(zone, _, _)| {
                if *zone == Zone::Trash {
                    CardZone::Trash
                } else {
                    CardZone::Hand
                }
            })
            .collect();
        let Some((selected, tamer)) = ctx.choose_cards_and_host(
            opts,
            zones,
            (1, 1),
            &tamers,
            false,
            &PLACE_PICK,
            &PLACE_TAMER,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((zone, index, _)) = selected
            .first()
            .and_then(|&position| cands.get(position))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let op = match zone {
            Zone::Trash => Op::PlaceTrashCardUnderTamer {
                player: p,
                trash_index: index,
                tamer,
            },
            _ => Op::PlaceUnderTamerFromHand {
                tamer,
                hand_indices: vec![index],
            },
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[Opponent's Turn]` ＜Blocker＞ while the carrier has the [Xros Heart] trait.
fn blocker_while_xros_heart_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt19_051::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-051",
    name: "アトラーバリスタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Xros Heart] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::XROS_HEART],
    // "also treated as [Ballistamon] for DigiXros" (Q3105, A7 name-alias).
    // "also treated as [Ballistamon] FOR DIGIXROS" (Q3105) — scoped, read only by a material slot.
    xros_also_named: &["バリスタモン"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash under any of your Tamers.",
                "【消滅時】自分の手札/トラッシュから、特徴に「クロスハート」/「ブルーフレア」を持つデジモンカード1枚を自分のテイマーの下に置ける。",
                "【消滅時】從我方手牌/廢卡區中，可將1張擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡放置在我方馴獸師下面。",
                "【消灭时】可以从我方的手牌/废弃区中，将1张拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师的下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until the end of your opponent's turn, 1 of your Digimon can't be returned to hands or decks by your opponent's effects and gets +3000 DP.",
                "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体は相手の効果で手札/デッキに戻らず、DP+3000。",
                "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝不會因對方的效果而放回手牌/卡組、DP值+3000。",
                "【登场时】【进化时】直到对方的回合结束为止，我方的1只数码宝贝不会因对方的效果而放回到手牌/卡组，且DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| protect_and_buff(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| protect_and_buff(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_place_under(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: blocker_while_xros_heart_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "バリスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Mikey Kudo",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_FLARE: CardDef = CardDef {
        number: "T-BF",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static RETURNER: CardDef = CardDef {
        number: "T-RET",
        name: "Returnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(5),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// Q3105 — "This card is only treated as [Ballistamon] for a DigiXros." No printed
    /// card makes an exact-[Ballistamon] read today, so the synthetic CONSUMER below stands in for
    /// one: it is the shape (a `[Digivolve] [Ballistamon]` line) an unconditional alias would
    /// wrongly answer.
    #[test]
    fn ballistamon_alias_applies_only_to_digixros() {
        // Reads the name OUTSIDE DigiXros: a printed `[Digivolve] [Ballistamon]: Cost 3` line.
        static CONSUMER: CardDef = CardDef {
            number: "T-BC051",
            name: "バリスタモンconsumermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digivolve: &[DigivolveReq {
                name_exact: Some("バリスタモン"),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        // Reads the name INSIDE DigiXros: a §7-2 material slot naming [Ballistamon].
        static XROS_HOST: CardDef = CardDef {
            number: "T-XH051",
            name: "Xroshostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digixros: &[XrosReq {
                materials: &[XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    name: crate::NameRequirement::Exact(&["バリスタモン"]),
                    ..XrosMaterialSpec::EMPTY
                }],
                cost_reduction: 3,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CONSUMER, &XROS_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-051"]));
        g.players[0].hand = vec!["T-BC051".into(), "T-XH051".into()];
        g.players[0].deck = vec!["BT19-051".into(), "BT19-051".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "outside DigiXros this card is not a [Ballistamon], so a `[Digivolve] [Ballistamon]` \
             line must not accept it (Q3105)"
        );
        assert!(
            legal.contains(&Action::DigiXros {
                player: 0,
                hand_idx: 1,
                materials: Vec::new(),
            }),
            "a §7-2 [Ballistamon] material slot still accepts this card"
        );
        // NON-DISCRIMINATING, stated so it is not mistaken for evidence: a material slot reads the
        // name with CONTAINS and "AtlurBallistamon" already contains "Ballistamon", so the DigiXros
        // half holds with or without the alias (the BT11-015 caveat).
        assert!(
            !crate::test_name_is(&CARD, "バリスタモン"),
            "the alias must not answer an exact-name read outside DigiXros"
        );
        assert!(
            crate::test_name_is(&CARD, "アトラーバリスタモン"),
            "printed name still matches"
        );
    }

    // [When Digivolving]: a chosen friendly Digimon gains the opponent-scoped return immunity
    // + +3000 DP.
    #[test]
    fn digivolving_protects_and_buffs() {
        let reg = Registry::new(vec![&CARD, &SRC4, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // [Xros Heart] Lv.4 source (cost-3 special line)
        g.players[0].battle.push(inst(2, &["T-MINE"])); // the friendly to protect
        g.players[0].hand = vec!["BT19-051".into()];
        g.players[0].deck = vec!["T-MINE".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // T-SRC4 satisfies both the Green Lv.4 (cost 4) and the [Xros Heart] (cost 3) lines —
                // answer the digivolve cost-line choice, then the protect pick.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 2);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "can't be returned by opp effects"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            7000,
            "4000 + 3000 (the buff)"
        );
    }

    // effect[0] [On Play]: same protect-and-buff body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_protects_and_buffs() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-MINE"])); // the friendly to protect
        g.players[0].hand = vec!["BT19-051".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 2);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "can't be returned by opp effects (via [On Play])"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            7000,
            "4000 + 3000 (the buff)"
        );
    }

    // The protection blocks an opponent's return-to-hand effect.
    #[test]
    fn protection_blocks_opponent_return() {
        let reg = Registry::new(vec![&CARD, &SRC4, &MINE, &RETURNER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they try to return our protected Digimon (iid 5)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        let mut mine = inst(5, &["T-MINE"]);
        mine.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByOpponentEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(mine);
        g.players[1].battle.push(inst(2, &["T-RET"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 5),
            "the protected Digimon stayed — the return was blocked"
        );
    }

    // The immunity is SCOPED: after the real [On Play] grant, your OWN effect still returns the
    // protected Digimon to hand (the printed text prohibits only "your opponent's effects").
    // Revert the grant to unscoped `ReturnByEffects` → the own-side bounce is blocked → fails.
    #[test]
    fn own_effect_still_returns_protected_digimon() {
        // p0 [Main]: return iid 2 (p0's OWN protected Digimon) to hand.
        static OWN_BOUNCER: CardDef = CardDef {
            number: "T-OBNC",
            name: "Ownbouncemon",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(2),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MINE, &OWN_BOUNCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-MINE"]));
        g.players[0].battle.push(inst(3, &["T-OBNC"]));
        g.players[0].hand = vec!["BT19-051".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 2)
                .contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)),
            "precondition: the protection is live"
        );
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MINE".to_string()),
            "your OWN effect still returns the protected Digimon to hand"
        );
    }

    // [On Deletion]: place a [Blue Flare] Digimon from hand under a Tamer.
    #[test]
    fn on_deletion_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC4, &TAMER, &BLUE_FLARE, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks and deletes p0's AtlurBallistamon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 40;
        let mut me = inst(1, &["T-SRC4", "BT19-051"]);
        me.suspended = true; // legal attack target
        g.players[0].battle.push(me);
        g.players[0].battle.push(inst(2, &["T-TM"]));
        g.players[0].hand = vec!["T-BF".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().expect("selection").kind,
                    );
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "AtlurBallistamon was deleted"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-BF"),
            "[Blue Flare] placed under the Tamer"
        );
    }

    // Inherited [Opponent's Turn] ＜Blocker＞: a buried AtlurBallistamon grants ＜Blocker＞ to a
    // [Xros Heart] carrier on the opponent's turn.
    #[test]
    fn inherited_blocker_on_opponent_turn_while_xros_heart() {
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → the [Opponent's Turn] inherited is live
        g.next_iid = 30;
        // Top = a [Xros Heart] Digimon, under = AtlurBallistamon → ＜Blocker＞ granted.
        g.players[0].battle.push(inst(1, &["BT19-051", "T-SRC4"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Xros Heart] top → ＜Blocker＞ (opp turn)"
        );
    }
}
