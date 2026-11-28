//! BT19-012 OmniShoutmon（オメガシャウトモン） — Red/Yellow Digimon / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Dragonkin]/[Xros Heart].
//! Digivolve: Red/Yellow Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] [Shoutmon]: Cost 4 / Lv.4 w/[Xros Heart]
//!           trait: Cost 3
//!         This card is also treated as [Shoutmon] for DigiXros.
//!         [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn. Then,
//!           delete 1 of their Digimon with 3000 DP or less.
//!         [On Deletion] You may place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from
//!           your hand or trash under any of your Tamers.
//! Inherited: [Your Turn] This Digimon with the [Xros Heart] trait gains ＜Rush＞.
//! Security: (none)
//! Q&A:
//!   Q3068: asked whether BT10-013 [Shoutmon X5]'s ＜Material Save 3＞ — its DigiXros requirements
//!          name [Shoutmon] — may place this card under a Tamer. Verbatim answer: "No, you can't.
//!          This card is only treated as [Shoutmon] for a DigiXros."

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_012::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt19_012::DELETE_PICK;
use crate::decision::prompt::catalog::bt19_012::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_012::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_012::PLACE_TAMER;

/// `[On Play]`/`[When Digivolving]` step 1: "1 of your opponent's Digimon gets -3000 DP for the turn."
fn debuff_opponent(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::ModifyDp {
                iid,
                delta: -3000,
                duration: Duration::ThisTurn,
            }],
            |ctx, _| delete_le3000(ctx),
        )),
        None => delete_le3000(ctx),
    }
}

/// Rule deletion waits until the entire printed effect finishes.
fn delete_le3000(ctx: &Ctx) -> RunResult {
    let cap = CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus());
    match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// "a Digimon card with the [Xros Heart] or [Blue Flare] trait".
fn xros_heart_or_blue_flare(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt19_012::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt19_012::TRAIT_EXACT_2.matches(&d))
}

/// `[On Deletion]`: optionally place 1 [Xros Heart]/[Blue Flare] Digimon from hand or trash under a Tamer.
fn on_deletion_place_under(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Hand then trash candidates (zone, index-in-zone, card).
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

/// inherited `[Your Turn]` ＜Rush＞ while the carrier has the [Xros Heart] trait.
fn rush_while_xros_heart_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt19_012::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-012",
    name: "オメガシャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Shoutmon]: Cost 4 (name-exact, no level gate).
        DigivolveReq {
            name_exact: Some("シャウトモン"),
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
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::XROS_HEART],
    // "also treated as [Shoutmon] FOR DIGIXROS" (Q3068) — DigiXros-scoped, never the unscoped alias.
    xros_also_named: &["シャウトモン"],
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn. Then, delete 1 of their Digimon with 3000 DP or less.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。その後、DP3000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。之後，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。此后，消灭对方1只DP不高于3000的数码宝贝。",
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
                run: |ctx| debuff_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_opponent(ctx),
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
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: rush_while_xros_heart_condition,
            grants: &[Modifier::Keyword(Property::Rush)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOUTMON: CardDef = CardDef {
        number: "T-SH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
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
    static FOE6000: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE3000: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// The alias is scoped — Q3068 "This card is only treated as [Shoutmon] for a
    /// DigiXros." As an unconditional `also_named` it answered this card's OWN
    /// `[Digivolve] [Shoutmon]: Cost 4` line, so a second copy in hand became a legal digivolution
    /// source for the copy already on the field. No other printed line of this card accepts a Lv.5
    /// [Dragonkin]/[Xros Heart] source, so the alias is the only thing that could make it legal.
    #[test]
    fn shoutmon_alias_applies_only_to_digixros() {
        // A DigiXros host whose only material slot names [Shoutmon].
        static XROS_HOST: CardDef = CardDef {
            number: "T-XH012",
            name: "Xroshostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digixros: &[XrosReq {
                materials: &[XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    name: crate::NameRequirement::Exact(&["シャウトモン"]),
                    ..XrosMaterialSpec::EMPTY
                }],
                cost_reduction: 3,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &XROS_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-012"]));
        g.players[0].hand = vec!["T-XH012".into(), "BT19-012".into()];
        g.players[0].deck = vec!["BT19-012".into(), "BT19-012".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 1,
                target: 1,
            }),
            "outside DigiXros this card is not a [Shoutmon], so a second copy cannot ride its own \
             `[Digivolve] [Shoutmon]: Cost 4` line onto the first (Q3068)"
        );
        assert!(
            legal.contains(&Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: Vec::new(),
            }),
            "a §7-2 [Shoutmon] material slot still accepts this card"
        );
        // NON-DISCRIMINATING, stated so it is not mistaken for evidence: a material slot reads the
        // name with CONTAINS, and the printed "OmniShoutmon" already contains "Shoutmon". The
        // assertion above holds with or without the alias (the BT11-015 caveat).
        assert!(
            !crate::test_name_is(&CARD, "シャウトモン"),
            "the alias must not answer an exact-name read outside DigiXros"
        );
        assert!(
            crate::test_name_is(&CARD, "オメガシャウトモン"),
            "printed name still matches"
        );
    }

    // [When Digivolving] from [Shoutmon] (the cost-4 name-exact line): -3000 on a 6000 foe drops it to
    // 3000, which the THEN-delete (≤3000) can then delete within the same printed effect.
    #[test]
    fn digivolve_debuff_then_delete_reaches_debuffed_foe() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &FOE6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SH"])); // Shoutmon source (cost-4 special line)
        g.players[0].hand = vec!["BT19-012".into()];
        g.players[0].deck = vec!["T-SH".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-F6"])); // 6000 → 3000 after -3000 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the -3000'd 6000 foe was then deleted (≤3000 after the debuff)"
        );
    }

    // [On Play]: same debuff-then-delete body as [When Digivolving], driven by a
    // direct hand play.
    #[test]
    fn on_play_debuff_then_delete_reaches_debuffed_foe() {
        let reg = Registry::new(vec![&CARD, &FOE6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-012".into()];
        g.players[1].battle.push(inst(10, &["T-F6"])); // 6000 → 3000 after -3000 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the -3000'd 6000 foe was then deleted by [On Play] (≤3000 after the debuff)"
        );
    }

    #[test]
    fn zero_dp_target_remains_in_the_same_printed_effect() {
        let reg = Registry::new(vec![&CARD, &FOE3000]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle.push(inst(10, &[FOE3000.number]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(DEBUFF_PICK.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        let d = e.decision().unwrap();
        assert_eq!(d.prompt.label.as_ref(), Some(DELETE_PICK.text()));
        assert!(
            matches!(&d.kind, DecisionKind::ChooseDigimon { options, .. } if options.contains(&10))
        );
        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 0);
        assert!(e.game().players[1].trash.is_empty());
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(e.game().players[1].trash, vec![FOE3000.number.to_string()]);
        assert_eq!(
            e.events()
                .iter()
                .filter(|event| matches!(event,
                    crate::ClientEvent::EffectActivated { source, .. }
                        if source.card.as_deref() == Some(CARD.number)
                ))
                .count(),
            1
        );
    }

    // [On Deletion]: place a [Blue Flare] Digimon from hand under a Tamer.
    #[test]
    fn on_deletion_places_blue_flare_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &TAMER, &BLUE_FLARE, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks and deletes p0's OmniShoutmon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 40;
        let mut omni = inst(1, &["T-SH", "BT19-012"]);
        omni.suspended = true; // legal attack target
        g.players[0].battle.push(omni);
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
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "OmniShoutmon was deleted"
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
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-BF"),
            "left the hand"
        );
    }

    // Inherited [Your Turn] ＜Rush＞: a buried OmniShoutmon ([Xros Heart]) grants ＜Rush＞ on your turn.
    #[test]
    fn inherited_rush_while_xros_heart() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // Top = a [Xros Heart] Digimon, under = OmniShoutmon → ＜Rush＞ granted.
        g.players[0].battle.push(inst(1, &["BT19-012", "T-SH"]));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Rush, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "[Xros Heart] top → ＜Rush＞"
        );
    }
}
