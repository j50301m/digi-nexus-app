//! BT19-038 JaegerDorulumon（イェーガードルルモン） — Digimon / Yellow·Green / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Beastkin]·[Xros Heart].
//! Digivolve: Yellow Lv.4: Cost 4 / Green Lv.4: Cost 4 (the two single-colour OR lines of the printed
//!   "Yellow/Green" cost-area requirement, §4-24 — NEVER one `&[Yellow,Green]` AND line).
//! Special Digivolution Condition: [Digivolve] Lv.4 w/[Xros Heart] trait: Cost 3.
//! [Effect]
//!   This card is also treated as [Dorulumon] for DigiXros.
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, until the end of their
//!     turn, 1 of their Digimon can't activate [When Digivolving] effects or unsuspend.
//!   [On Deletion] You may place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your
//!     hand or trash under any of your Tamers.
//! [Inherited] [Your Turn] This Digimon with the [Xros Heart] trait gains ＜Piercing＞.
//! [Security] (none)
//! Q&A: Q3094 — asked whether BT10-013 [Shoutmon X5]'s ＜Material Save 3＞ (its DigiXros
//!   requirements name [Dorulumon]) may place this card under a Tamer. Verbatim answer: "No, you
//!   can't. This card is only treated as [Dorulumon] for a DigiXros."
//!   Q5541/Q5543 — "can't activate [When Digivolving] effects" stops the [When Digivolving] trigger even
//!   when another effect tries to activate it; Q5542 — the same card can still activate its [When
//!   Attacking] effect; Q5544 — it can't even process the "by" cost half.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_038::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_038::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_038::PLACE_TAMER;
use crate::decision::prompt::catalog::bt19_038::RESTRICT_PICK;
use crate::decision::prompt::catalog::bt19_038::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent Digimon, then 1 opponent Digimon (possibly the
/// same) can't activate [When Digivolving] effects or unsuspend until the end of their turn.
fn suspend_then_restrict(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(s) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        ops.push(Op::Suspend { iid: s });
    }
    if ops.is_empty() {
        return restrict_opponent(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| restrict_opponent(ctx)))
}

fn restrict_opponent(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let dur = until_their_turn_end(ctx);
    if let Some(r) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)? {
        ops.push(Op::Restrict {
            iid: r.clone(),
            restriction: Restriction::WhenDigivolvingEffects,
            duration: dur.clone(),
        });
        ops.push(Op::Restrict {
            iid: r,
            restriction: Restriction::Unsuspend,
            duration: dur,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// "a Digimon card with the [Xros Heart] or [Blue Flare] trait".
fn xros_heart_or_blue_flare(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt19_038::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt19_038::TRAIT_EXACT_2.matches(&d))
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
        return Ok(Outcome::Nothing);
    }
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

/// inherited `[Your Turn]` ＜Piercing＞ while the carrier's top has the [Xros Heart] trait.
fn xros_heart_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt19_038::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-038",
    name: "イェーガードルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::XROS_HEART],
    // "also treated as [Dorulumon] FOR DIGIXROS" (Q3094) — scoped, read only by a material slot.
    xros_also_named: &["ドルルモン"],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: xros_heart_piercing_condition,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, until the end of their turn, 1 of their Digimon can't activate [When Digivolving] effects or unsuspend.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、アクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且无法转换为活跃状态。",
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
                run: |ctx| suspend_then_restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_restrict(ctx),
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static OPP1: CardDef = CardDef {
        number: "T-OPP1",
        name: "Opp1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    /// Q3094 — "This card is only treated as [Dorulumon] for a DigiXros." No printed card
    /// makes an exact-[Dorulumon] read today, so the synthetic CONSUMER below stands in for one: it
    /// is the shape (a `[Digivolve] [Dorulumon]` line) an unconditional alias would wrongly answer.
    #[test]
    fn dorulumon_alias_applies_only_to_digixros() {
        // Reads the name OUTSIDE DigiXros: a printed `[Digivolve] [Dorulumon]: Cost 3` line.
        static CONSUMER: CardDef = CardDef {
            number: "T-DC038",
            name: "ドルルモンconsumermon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digivolve: &[DigivolveReq {
                name_exact: Some("ドルルモン"),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        // Reads the name INSIDE DigiXros: a §7-2 material slot naming [Dorulumon].
        static XROS_HOST: CardDef = CardDef {
            number: "T-XH038",
            name: "Xroshostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digixros: &[XrosReq {
                materials: &[XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    name: crate::NameRequirement::Exact(&["ドルルモン"]),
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
        g.players[0].battle.push(inst(1, &["BT19-038"], false));
        g.players[0].hand = vec!["T-DC038".into(), "T-XH038".into()];
        g.players[0].deck = vec!["BT19-038".into(), "BT19-038".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "outside DigiXros this card is not a [Dorulumon], so a `[Digivolve] [Dorulumon]` line \
             must not accept it (Q3094)"
        );
        assert!(
            legal.contains(&Action::DigiXros {
                player: 0,
                hand_idx: 1,
                materials: Vec::new(),
            }),
            "a §7-2 [Dorulumon] material slot still accepts this card"
        );
        // NON-DISCRIMINATING, stated so it is not mistaken for evidence: a material slot reads the
        // name with CONTAINS and "JaegerDorulumon" already contains "Dorulumon", so the DigiXros
        // half holds with or without the alias (the BT11-015 caveat).
        assert!(
            !crate::test_name_is(&CARD, "ドルルモン"),
            "the alias must not answer an exact-name read outside DigiXros"
        );
        assert!(
            crate::test_name_is(&CARD, "イェーガードルルモン"),
            "printed name still matches"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
    }

    // [When Digivolving]: suspend an opponent Digimon, then restrict it (can't [WhenDigi] / unsuspend).
    #[test]
    fn when_digivolving_suspends_and_restricts() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &OPP1]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y4"], false)); // a Lv.4 [Xros Heart] source (cost-3 line)
        g.players[0].hand = vec!["BT19-038".into()];
        g.players[0].deck = vec!["T-Y4".into(), "T-Y4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP1"], false));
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
                // The source (Yellow Lv.4 [Xros Heart]) matches two digivolve lines (cost 3 / cost 4),
                // so the engine asks which to use — take the first (the cost-3 [Xros Heart] line).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => {
                    if e.decision().unwrap().prompt.label.as_ref() == Some(&RESTRICT_PICK) {
                        assert!(e.game().players[1].battle[0].suspended);
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(opp.suspended, "the opponent's Digimon was suspended");
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "can't activate [When Digivolving] effects"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "can't unsuspend"
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_suspends_and_restricts() {
        let reg = Registry::new(vec![&CARD, &OPP1]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-038".into()];
        g.players[1].battle.push(inst(10, &["T-OPP1"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    if e.decision().unwrap().prompt.label.as_ref() == Some(&RESTRICT_PICK) {
                        assert!(e.game().players[1].battle[0].suspended);
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(
            opp.suspended,
            "the opponent's Digimon was suspended by [On Play]"
        );
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "can't activate [When Digivolving] effects"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "can't unsuspend"
        );
    }

    // [On Deletion]: place a [Blue Flare] Digimon from hand under a Tamer.
    #[test]
    fn on_deletion_places_blue_flare_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &BLUE_FLARE, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they attack and delete p0's JaegerDorulumon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-038"], true)); // suspended → a legal attack target
        g.players[0].battle.push(inst(2, &["T-TAM"], false));
        g.players[0].hand = vec!["T-BF".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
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
            "JaegerDorulumon was deleted"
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

    // Inherited [Your Turn] ＜Piercing＞ while the carrier has the [Xros Heart] trait.
    #[test]
    fn inherited_piercing_while_xros_heart() {
        let reg = Registry::new(vec![&CARD, &YELLOW4]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // Top = a [Xros Heart] Digimon, under = JaegerDorulumon → ＜Piercing＞ on your turn.
        g.players[0]
            .battle
            .push(inst(1, &["BT19-038", "T-Y4"], false));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Xros Heart] top → ＜Piercing＞"
        );
    }
}
