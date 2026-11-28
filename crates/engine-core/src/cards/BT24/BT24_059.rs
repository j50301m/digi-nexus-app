//! BT24-059 Sharkmon（シャークモン） — Digimon / Black·Blue / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Cyborg]/[Titan]/[TS]. (Rule) Trait: Has [Aquatic] Type.
//! Digivolve: Black·Blue Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Aqua] or [Sea Animal] in any trait or
//!   w/[TS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//!   [On Deletion] Reveal the top 3 cards of your deck. You may play 1 play cost 7 or lower [TS]
//!     trait card suspended among them without paying the cost. Trash the rest.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] By placing 1 of your other Digimon as this Digimon's bottom
//!     digivolution card, it unsuspends.
//! Security: (none)
//! (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_059::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt24_059::PLACE_GATE;
use crate::decision::prompt::catalog::bt24_059::PLACE_PICK;
use crate::decision::prompt::catalog::bt24_059::PLAY_GATE;

/// A play cost 7 or lower [TS] trait card.
fn le_cost7_ts(d: &impl CardTraits) -> bool {
    d.is_play_cost_at_most(7) && crate::card_query::catalog::bt24_059::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 1＞ 1 opponent Digimon.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

/// `[On Deletion]` (M11): reveal 3; you may play 1 ≤cost-7 [TS] card SUSPENDED for free; trash the
/// rest.
fn on_deletion_reveal_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            if reveal.iter().any(le_cost7_ts)
                && let Some(&offset) = ctx
                    .for_play(
                        ctx.controller,
                        CardZone::Deck,
                        pick_cards_from_revealed_where(ctx, &reveal, le_cost7_ts, 0, 1, &PLAY_GATE),
                    )?
                    .first()
            {
                return Ok(Outcome::then_sequence(
                    vec![Op::PlayRevealedCard {
                        batch: batch.clone(),
                        offset,
                        trigger_on_play: true,
                        enters_suspended: true,
                    }],
                    move |_, _| Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }])),
                ));
            }
            Ok(Outcome::Sequence(vec![Op::TrashRevealed { batch }]))
        },
    ))
}

/// Inherited `[When Attacking][OPT]`: by placing 1 OTHER of your Digimon as this Digimon's bottom
/// digivolution card, this Digimon unsuspends.
static INHERITED_PLACE_UNDER_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| matches!(ctx.event.clone(), Event::Attacking { iid, .. } if ctx.self_iid.clone() == Some(iid.clone())),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(iid) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-059",
    name: "シャークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 dual colour = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [特殊進化] 〔進化〕特徴に「水棲」を含むLv.4/特徴に「TS」を持つLv.4:コスト3
        DigivolveReq {
            level: Some(4),
            cost: 3,
            trait_fragments: &["水棲"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["水棲型"],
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
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体を≪退化1≫。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By placing 1 of your other Digimon as this Digimon's bottom digivolution card, it unsuspends.",
                "【アタック時】[ターンに1回]他の自分のデジモン1体をこのデジモンの進化元の下に置くことで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］將我方1隻其他的數碼寶貝放置在此數碼寶貝的進化元下面，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]可将我方另1只数码宝贝置于此数码宝贝的进化源最下方，并将此数码宝贝转换为活跃状态。",
            ),
        },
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
                "[On Deletion] Reveal the top 3 cards of your deck. You may play 1 play cost 7 or lower [TS] trait card suspended among them without paying the cost. Trash the rest.",
                "【消滅時】自分のデッキの上から3枚オープンする。その中の特徴に「TS」を持つ登場コスト7以下のカード1枚をコストを支払わずにレスト状態で登場できる。残りは破棄する。",
                "【消滅時】從我方卡組最上面翻開3張卡片。其中1張擁有「TS」特徵登場消耗值7以下的卡片不需耗費消耗值即可以休息狀態登場。廢除其餘卡片。",
                "【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用以休息状态登场其中1张拥有“TS”特征且登场费用不高于7的卡牌。剩余的卡牌丢弃。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_reveal_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PLACE_UNDER_UNSUSPEND_STAGES,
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
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "Oppundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TSCARD: CardDef = CardDef {
        number: "T-TS",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Black Lv.4 digivolve target for the printed line (cost 4).
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "Host4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 60;
        g
    }

    #[test]
    fn digivolve_lines_and_rule_trait() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(4) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(4) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.trait_fragments == ["水棲"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 3)
        );
        assert!(CARD.rule_traits.contains(&"水棲型"), "(Rule) Has [Aquatic]");
    }

    // [On Play]: ＜De-Digivolve 1＞ trims the opponent Digimon's top digivolution card.
    #[test]
    fn on_play_de_digivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_UNDER]);
        let mut g = game();
        g.players[0].hand = vec!["BT24-059".into()];
        // The opponent's Digimon: OPP on top of OPP_UNDER (De-Digivolve 1 peels OPP → OPP_UNDER top).
        g.players[1]
            .battle
            .push(inst(10, &["T-OU", "T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OU"),
            "＜De-Digivolve 1＞ trashed the top digivolution card"
        );
    }

    // [On Deletion] (M11): reveal 3, play the [TS] card SUSPENDED for free, trash the rest.
    #[test]
    fn on_deletion_plays_ts_suspended_and_trashes_rest() {
        for (accept, blocked) in [(true, false), (false, false), (true, true)] {
            let mut g = game();
            g.turn = 1; // player 1's turn — they use the DELETER Option to delete Sharkmon.
            // Sharkmon on the field; a big opponent attacker will delete it, firing [On Deletion].
            g.players[0].battle.push(inst(1, &["BT24-059"], false));
            // Revealed top 3 (tail = top): TSCARD(o0, cost 6 [TS] — playable), PLAIN(o1), PLAIN(o2).
            g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-TS".into()];
            // A p1 Option that deletes Sharkmon (iid 1) by effect.
            static DELETER: CardDef = CardDef {
                number: "T-DEL",
                name: "Deleter",
                card_type: CardType::Option,
                colors: &[Color::Red],
                play_cost: CardNumber::new(0),
                effects: &[Effect::option_use(EffectProgram {
                    turn: TurnScope::Unmarked,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                })],
                ..CardDef::EMPTY
            };
            let reg = Registry::new(vec![&CARD, &TSCARD, &PLAIN, &OPP, &DELETER]);
            g.players[1].hand = vec!["T-DEL".into()];
            // §4-22: the Red Option (DELETER) needs a red field Digimon/Tamer on player 1's board.
            g.players[1].battle.push(inst(20, &["T-OPP"], false));
            g.memory = 0;
            g.cant_play_digimon_by_effect = blocked.then_some(0);
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 1,
                hand_idx: 0,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        assert_eq!(e.decision().unwrap().prompt.revealed.len(), 3);
                        assert!(e.game().players[0].deck.is_empty());
                        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Bool(accept))
                    }
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            assert_eq!(r, StepResult::Idle);
            let played = c.players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some("T-TS"));
            assert_eq!(played.is_some(), accept && !blocked);
            if let Some(played) = played {
                assert!(played.suspended);
            }
            assert_eq!(
                c.players[0].trash.iter().any(|c| c == "T-TS"),
                !accept || blocked
            );
            // The rest (2 PLAINs) were trashed.
            assert_eq!(
                c.players[0].trash.iter().filter(|x| *x == "T-PLN").count(),
                2,
                "the rest were trashed"
            );
        }
    }

    // Inherited [When Attacking][OPT]: place 1 other Digimon as the carrier's bottom digivolution
    // card → the carrier unsuspends.
    #[test]
    fn inherited_place_under_unsuspends_carrier() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &TSCARD]);
        let mut g = game();
        // The carrier's TOP is TSCARD; BT24-059 sits UNDER it, so its INHERITED box is live. The
        // carrier is unsuspended so it can declare the attack (which then suspends it — the box
        // unsuspends it back).
        g.players[0]
            .battle
            .push(inst(1, &["BT24-059", "T-TS"], false));
        g.players[0].battle.push(inst(2, &["T-PLN"], false)); // the OTHER Digimon to place under
        g.players[1].security = vec![SecCard::down("T-PLN".into())]; // DP 4000 < 6000: attacker survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert!(
            !carrier.suspended,
            "the carrier unsuspended (attack-declaration suspend undone)"
        );
        assert_eq!(
            carrier.stack_bottom().map(String::as_str),
            Some("T-PLN"),
            "the placed Digimon became the bottom digivolution card"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the placed Digimon left as a source"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Sharkmon ＜De-Digivolve 1＞s an opponent Digimon.
    #[test]
    fn when_digivolving_de_digivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST4, &OPP, &OPP_UNDER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-HOST4"], false));
        g.players[0].hand = vec!["BT24-059".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-OU", "T-OPP"], false));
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OU"),
            "＜De-Digivolve 1＞ trashed the top digivolution card"
        );
    }
}
