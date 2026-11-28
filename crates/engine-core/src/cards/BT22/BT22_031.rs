//! BT22-031 GoldNumemon（ゴールドヌメモン） — Digimon / Yellow·Black / Lv.4 / DP 2000 / play 5 / Champion / Virus /
//!   [Mutant]·[CS].
//! Digivolve: Yellow/Black Lv.3: Cost 3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Numemon] in name or Lv.3 w/[CS] trait: Cost 2
//!   [On Play] [When Digivolving] Give 1 of your opponent's Digimon ＜Security A. -2＞ until their turn
//!     ends. Then, if this Digimon's stack has 2 or more same-level cards, this Digimon may digivolve
//!     into [PlatinumNumemon] in the hand for a digivolution cost of 4, ignoring digivolution requirements.
//! [Inherited] [Your Turn] [Once Per Turn] When this Digimon would digivolve into a Digimon card with
//!   the [CS] trait, reduce the digivolution cost by 1.
//! [Security] (none)
//! Q&A: Q4879 — "2 or more same-level cards" = 2+ cards of the SAME level among ALL stacked cards (e.g.
//!   a Lv.5 with a Lv.5 digivolution card, or a Lv.6 with two Lv.5 digivolution cards).

use crate::card_query::catalog::bt22_031 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_031::SEC_PICK;

use crate::decision::prompt::catalog::bt22_031::DIGI_PICK;

/// "into a Digimon card with the [CS] trait" — the inherited cost-cut predicate.
fn into_cs_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt22_031::TRAIT_EXACT_1.matches(&d)
}

/// Inherited `[Your Turn][Once Per Turn]` 「このデジモンが特徴に「CS」を持つデジモンカードに進化
/// するとき、支払う進化コスト-1」. §15-14-1 counts the reduction per turn, which
/// `CardDef::digivolve_cost_mods` has no field for — so it rides a `WouldDigivolve` window whose
/// `once_per_turn` key the engine keeps (BT18-021 is the same shape).
fn inherited_cs_discount(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing); // only the carrier this box sits under
    }
    if !ctx.registry.get(into).is_some_and(into_cs_digimon) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

/// Q4879: whether `iid`'s stack has 2+ cards of the SAME level (among ALL stacked cards).
fn stack_has_two_same_level<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    stack_has_same_level_pair(game, registry, iid)
}

fn effect(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) "Give 1 of your opponent's Digimon ＜Security A. -2＞ until their turn ends."
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_PICK)? {
        ops.push(Op::GrantKeyword {
            targets: vec![t],
            keyword: Kw::SecurityAttack(-2),
            duration: until_their_turn_end(ctx),
        });
    }
    if ops.is_empty() {
        digivolve_platinum(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            digivolve_platinum(ctx)
        }))
    }
}

fn digivolve_platinum(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // (2) "Then, if this Digimon's stack has 2+ same-level cards, this may digivolve into
    //     [PlatinumNumemon] in the hand for cost 4, ignoring requirements." (optional "may")
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Sequence(ops));
    };
    if stack_has_two_same_level(ctx.game, ctx.registry, me.clone()) {
        let platinum: Vec<(usize, CardId)> = ctx
            .effect_digivolve_candidates(
                &me,
                CardZone::Hand,
                &crate::effect_evolution::catalog::bt22_031::IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| query::NAME_EXACT_1.matches(&d),
            )
            .into_iter()
            .filter_map(|i| ctx.game.own_hand().get(i).cloned().map(|card| (i, card)))
            .collect();
        if !platinum.is_empty() {
            let opts: Vec<CardId> = platinum.iter().map(|(_, c)| c.clone()).collect();
            if let Some(&pick) = ctx.pick_from_cards_prompt(opts, 0, 1, &DIGI_PICK)?.first()
                && let Some((hand_index, _)) = platinum.get(pick).cloned()
            {
                ops.push(Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: me,
                    hand_index,
                    payment: Payment::Specified(4),
                    requirements: crate::effect_evolution::catalog::bt22_031::IGNORE_ALL.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                });
            }
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-031",
    name: "ゴールドヌメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // DB "Yellow/Black Lv.3 cost 3" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "Lv.4 w/[Numemon] in name OR Lv.3 w/[CS] trait: Cost 2".
        DigivolveReq {
            level: Some(4),
            cost: 2,
            name: Some("ヌメモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::CS],
    effect_texts: &[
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
                "[On Play] [When Digivolving] Give 1 of your opponent's Digimon ＜Security A. -2＞ until their turn ends. Then, if this Digimon's stack has 2 or more same-level cards, this Digimon may digivolve into [PlatinumNumemon] in the hand for a digivolution cost of 4, ignoring digivolution requirements.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-2≫を与える。その後、このデジモンにLv.の同じカードが2枚以上重ねられているなら、このデジモンを手札の「プラチナヌメモン」に進化条件を無視して進化コスト4で進化できる。",
                "【登場時】【進化時】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-2》。之後，若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，此數碼寶貝可無視進化條件耗費進化消耗值4進化成手牌中的「白金鼻涕獸」。",
                "【登场时】【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-2》效果。此后，若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则可以将此数码宝贝无视进化条件且支付4费用进化成手牌中的“白金鼻涕兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon would digivolve into a Digimon card with the [CS] trait, reduce the digivolution cost by 1.",
                "【自分のターン】[ターンに1回]このデジモンが特徴に「CS」を持つデジモンカードに進化するとき、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化成擁有「CS」特徵的數碼寶貝卡時，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化成拥有“CS”特征的数码宝贝卡牌时，需支付的进化费用-1。",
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
                run: |ctx| effect(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| effect(ctx),
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_cs_discount(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Two same-level (Lv.3) cards to build a qualifying stack, and a Lv.4 source top.
    static LV3A: CardDef = CardDef {
        number: "T-L3A",
        name: "Lv3a",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLATINUM: CardDef = CardDef {
        number: "T-PLAT",
        name: "プラチナヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn same_level_stack_detection() {
        let reg = Registry::new(vec![&CARD, &LV3A]);
        let mut g = Game::new();
        g.next_iid = 50;
        // GoldNumemon (Lv.4) on top of two Lv.3 cards → NOT 2-same-level for the two Lv.3s? T-L3A + T-L3A
        // are both Lv.3 ⇒ qualifies (two Lv.3 cards).
        g.players[0]
            .battle
            .push(inst(1, &["T-L3A", "T-L3A", "BT22-031"]));
        assert!(
            stack_has_two_same_level(
                crate::CardBoard::test_full(&g, 0),
                &reg,
                crate::CardBoard::test_full(&g, 0).test_reference(1)
            ),
            "two Lv.3 digivolution cards → qualifies"
        );
        *g.players[0].battle[0].stack_mut() = vec!["T-L3A".into(), "BT22-031".into()];
        assert!(
            !stack_has_two_same_level(
                crate::CardBoard::test_full(&g, 0),
                &reg,
                crate::CardBoard::test_full(&g, 0).test_reference(1)
            ),
            "one Lv.3 + one Lv.4 → no two-same-level"
        );
    }

    // [On Play]: give an opponent Digimon ＜Security A. -2＞.
    #[test]
    fn on_play_gives_security_attack_minus_2() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT22-031".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Keyword(Property::SecurityAttack(-2))),
            "opponent Digimon has ＜Security A. -2＞"
        );
    }

    // [When Digivolving] part 2: digivolve GoldNumemon onto a two-Lv.3 stack (→ 2-same-level), then it
    // may digivolve into [PlatinumNumemon] in hand for cost 4.
    #[test]
    fn when_digivolving_digivolves_into_platinum() {
        let reg = Registry::new(vec![&CARD, &LV3A, &PLATINUM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        // A yellow Lv.3 top over a Lv.3 dv card — digivolving GoldNumemon on makes the stack
        // [Lv.3, Lv.3, GoldNumemon] (two Lv.3s ⇒ Q4879 qualifies).
        g.players[0].battle.push(inst(1, &["T-L3A", "T-L3A"]));
        g.players[0].hand = vec!["BT22-031".into(), "T-PLAT".into()];
        g.players[0].deck = vec!["T-L3A".into(), "T-L3A".into(), "T-L3A".into()]; // §8-1-3 draws
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-PLAT"),
            "GoldNumemon digivolved into [PlatinumNumemon] via the [When Digivolving] part 2"
        );
    }

    #[test]
    fn security_reduction_finishes_before_optional_digivolution() {
        let reg = Registry::new(vec![&CARD, &LV3A, &PLATINUM, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        // A yellow Lv.3 top over a Lv.3 dv card — digivolving GoldNumemon on makes the stack
        // [Lv.3, Lv.3, GoldNumemon] (two Lv.3s ⇒ Q4879 qualifies).
        g.players[0].battle.push(inst(1, &["T-L3A", "T-L3A"]));
        g.players[0].hand = vec!["BT22-031".into(), "T-PLAT".into()];
        g.players[0].deck = vec!["T-L3A".into(), "T-L3A".into(), "T-L3A".into()]; // §8-1-3 draws
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.label.as_ref(),
                        Some(DIGI_PICK.text())
                    );
                    assert!(
                        crate::collect_modifiers(e.game(), &reg, 10)
                            .contains(&Modifier::Keyword(Property::SecurityAttack(-2)))
                    );
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT22-031"),
            "declining keeps the completed security reduction"
        );
    }

    // A Lv.5 [CS] Digimon in hand, digivolving from a Lv.4 for a printed cost of 3 — so the
    // inherited discount brings it to 2.
    static CS_TARGET: CardDef = CardDef {
        number: "T-CSTGT",
        name: "CSmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // The same card WITHOUT the [CS] trait — the discount must not apply to it.
    static PLAIN_TARGET: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static CARRIER4: CardDef = CardDef {
        number: "T-CAR4",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn digivolve_paying(into: &'static CardDef) -> i32 {
        let reg = Registry::new(vec![&CARD, &CARRIER4, into, &LV3A]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 20;
        // BT22-031 as a DIGIVOLUTION CARD under the Lv.4 carrier - where its inherited box lives.
        g.players[0].battle.push(inst(1, &["BT22-031", "T-CAR4"]));
        g.players[0].hand = vec![into.number.into()];
        g.players[0].deck = vec!["T-L3A".into()]; // 8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        8 - e.committed().memory
    }

    // Inherited [Your Turn]: digivolving the carrier into a [CS] Digimon costs 1 less.
    #[test]
    fn inherited_cs_discount_is_paid() {
        assert_eq!(digivolve_paying(&CS_TARGET), 2, "printed 3 - 1 = 2 paid");
    }

    // ... and only to a [CS] target: an identical non-[CS] card pays the printed cost.
    #[test]
    fn inherited_cs_discount_skips_a_non_cs_target() {
        assert_eq!(digivolve_paying(&PLAIN_TARGET), 3, "printed 3, no discount");
    }

    // §15-14-1 [ターンに1回]: the reduction has ONE key per turn. A second [CS] digivolution of
    // the same carrier in the same turn pays the printed cost in full.
    #[test]
    fn the_inherited_cs_discount_is_once_per_turn() {
        static CS_TARGET6: CardDef = CardDef {
            number: "T-CS6",
            name: "CS6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            digivolve: &[DigivolveReq {
                colors: &[Color::Yellow],
                level: Some(5),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            traits: &[crate::TypeTrait::CS],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER4, &CS_TARGET, &CS_TARGET6, &LV3A]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT22-031", "T-CAR4"]));
        g.players[0].hand = vec!["T-CSTGT".into(), "T-CS6".into()];
        g.players[0].deck = vec!["T-L3A".into(); 4]; // §8-1-3 draws
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(8 - e.committed().memory, 2, "first [CS] digivolve: 3 − 1");
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(
            8 - e.committed().memory,
            2 + 4,
            "the second one this turn has no key left and pays the printed 4"
        );
    }
}
