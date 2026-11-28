//! BT8-069 Ouryumon（オウリュウモン） — Black Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Beast Dragon]/[X-Antibody], Vaccine.
//! Digivolve: Black Lv.5: Cost 4.
//! Effect: [When Digivolving] You may place 1 card with [X-Antibody] in its traits from your hand
//!         under this Digimon as its bottom digivolution card to delete 1 of your opponent's Digimon
//!         with a play cost of 7 or less.
//!         [Your Turn][Once Per Turn] When one of your effects places a digivolution card under one
//!         of your Digimon, this Digimon gets +2000 DP and can't be deleted by your opponent's
//!         effects until the end of your opponent's next turn.
//! Inherited: [End of Attack][Once Per Turn] If this Digimon has [Alphamon] in its name, unsuspend it.
//! Security: (none)
//!
//! References: §15-7, §15-7-5.

use crate::card_query::catalog::bt8_069 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_069::DELETE_PICK;
use crate::decision::prompt::catalog::bt8_069::PLACE_GATE;
use crate::decision::prompt::catalog::bt8_069::PLACE_PICK;

fn x_antibody(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt8_069::TRAIT_EXACT_1.matches(&d)
}

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_host) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: x_antibody,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // The delete is mandatory once the placement cost is paid.
            let Some(victim) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_play_cost(7),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
        }),
    }),
};

/// effect[1] `[Your Turn][Once Per Turn]` (`When::AnyUnderPlaced`,): when one of YOUR
/// effects places a digivolution card under one of your Digimon (any friendly host — the N3
/// sweep scopes the host to this card's own side), this Digimon gets +2000 DP and can't be
/// deleted by your OPPONENT's effects until the end of the opponent's (next) turn.
fn on_own_effect_under_placed(ctx: &Ctx) -> RunResult {
    let Event::UnderPlaced { by, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Your Turn]" + "one of YOUR effects" (an opponent's effect placing under your Digimon
    // does not qualify).
    if ctx.game.turn() != ctx.controller || by != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "until the end of your opponent's next turn" — fired on our own turn, so the opponent's
    // NEXT turn is the immediately following one.
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: me.clone(),
            delta: 2000,
            duration: dur.clone(),
        },
        // "can't be deleted by your OPPONENT's effects" — opponent-source-scoped:
        // an own-side "delete 1 of your Digimon" cost inside the window still works.
        Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::DeletionByOpponentEffects,
            duration: dur,
        },
    ]))
}

/// inherited `[End of Attack][Once Per Turn]`: if the CARRIER's top name contains "Alphamon",
/// unsuspend it.
fn inherited_end_of_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let is_alphamon = top_card_def(ctx.game, ctx.registry, &me)
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_ALPHAMON));
    if !is_alphamon {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-069",
    name: "オウリュウモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEAST_DRAGON, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] If this Digimon has [Alphamon] in its name, unsuspend it.",
                "【アタック終了時】[ターンに1回]このデジモンが名称に「アルファモン」を含むとき、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］此數碼寶貝名稱包含「阿爾法獸」時，此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]当此数码宝贝的名称中包含“阿尔法兽”时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may place 1 card with [X-Antibody] in its traits from your hand under this Digimon as its bottom digivolution card to delete 1 of your opponent's Digimon with a play cost of 7 or less.",
                "【進化時】自分の手札から、特徴に「X抗体」を持つカード1枚をこのデジモンの進化元の1番下に置くことで、登場コスト7以下の相手のデジモン1体を消滅させる。",
                "【進化時】從我方手牌中，將1張擁有「X抗體」特徵的卡片放置在此數碼寶貝的進化元最下面，並消滅對方1隻登場消耗值7以下的數碼寶貝。",
                "【进化时】可从我方的手牌中，将1张拥有“X抗体”特征的卡牌置于此数码宝贝的进化源最下方，并消灭对方1只登场费用不高于7的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your effects places a digivolution card under one of your Digimon, this Digimon gets +2000 DP and can't be deleted by your opponent's effects until the end of your opponent's next turn.",
                "【自分のターン】[ターンに1回]自分の効果で自分のデジモンの進化元が増えた時、次の相手のターン終了時まで、このデジモンをDP+2000し、このデジモンは相手の効果では消滅しない。",
                "【我方回合】［每回合1次］因我方的效果增加我方數碼寶貝的進化元時，在下一個對方回合結束前，此數碼寶貝的DP值+2000，此數碼寶貝不會因對方的效果而消滅。",
                "【我方的回合】[每回合1次]当我方数码宝贝的进化源因我方的效果而增加时，直到下个对方的回合结束时为止，此数码宝贝的DP+2000，且此数码宝贝不会因对方的效果而被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        // The N3 board-wide under-placement observer (any friendly host).
        Effect::new(
            When::AnyUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_own_effect_under_placed(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A hand [X-Antibody]-trait card to place under (an Option here, to show "any card" — not
    // type-restricted).
    static X_CARD: CardDef = CardDef {
        number: "T-XCARD",
        name: "Xoption",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // An opponent Digimon with play cost ≤ 7 (delete target).
    static OPP_LE7: CardDef = CardDef {
        number: "T-OPP7",
        name: "Opp7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with play cost 8 (out of range).
    static OPP_BIG: CardDef = CardDef {
        number: "T-OPP8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // An [Alphamon]-named Lv.7 top (carries the Ouryumon inherited box) for the EndOfAttack test.
    static ALPHAMON_TOP: CardDef = CardDef {
        number: "T-ALPHA",
        name: "アルファモン Ouryuken",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(16),
        ..CardDef::EMPTY
    };
    // A weak opponent Digimon for the attack to reach [End of Attack].
    static OPP_WEAK: CardDef = CardDef {
        number: "T-OPPW",
        name: "Oppweak",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 50;
        g
    }

    // effect[0]: digivolve into Ouryumon → place an [X-Antibody] hand card under (bottom) → delete the
    // cost-7 foe (the cost-8 foe is out of range).
    #[test]
    fn when_digivolving_places_x_card_and_deletes_le7() {
        let reg = Registry::new(vec![&CARD, &BASE, &X_CARD, &OPP_LE7, &OPP_BIG]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"], false)); // digivolve source (black Lv.5)
        g.players[0].hand = vec!["BT8-069".into(), "T-XCARD".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP7"], false)); // cost 7 — deletable
        g.players[1].battle.push(inst(11, &["T-OPP8"], false)); // cost 8 — out of range
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the placement
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the X card
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&11),
                        "the cost-8 foe is out of the ≤7 scope"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top() == Some(&"BT8-069".to_string()))
            .expect("host");
        assert_eq!(
            me.stack_bottom(),
            Some(&"T-XCARD".to_string()),
            "[X-Antibody] card placed at the BOTTOM"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-7 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-8 foe survives"
        );
    }

    // effect[0] decline path: the gate IS offered (§15-7-5 — see the sibling test below), and
    // answering no pays nothing and places nothing.
    #[test]
    fn declining_the_place_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &X_CARD, &OPP_BIG]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT8-069".into(), "T-XCARD".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3];
        g.players[1].battle.push(inst(11, &["T-OPP8"], false)); // only a cost-8 foe (no ≤7 target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XCARD"),
            "declined — the X card stayed in hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-8 foe untouched"
        );
    }

    // Regression: effect[1] is a BOARD-WIDE observer — your effect placing a
    // digivolution card under a DIFFERENT friendly Digimon buffs Ouryumon (+2000 DP + effect-
    // deletion immunity), and [Once Per Turn] caps a second placement. Revert the
    // `When::AnyUnderPlaced` effect out of the CardDef → no buff → this fails.
    #[test]
    fn own_effect_under_placement_on_other_digimon_buffs_ouryumon() {
        // A p0 [Main] driver: place p0's hand card 0 under iid 2 (the OTHER Digimon).
        static PLACER: CardDef = CardDef {
            number: "T-PLC",
            name: "Placermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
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
                            crate::OpData::PlaceHandCardUnderAsDigivolution {
                                host: ctx.game.test_reference(2),
                                hand_index: 0,
                                bottom: true,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &X_CARD, &PLACER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-069"], false)); // Ouryumon (the observer)
        g.players[0].battle.push(inst(2, &["T-BASE"], false)); // the placement host (ANOTHER Digimon)
        g.players[0].battle.push(inst(3, &["T-PLC"], false)); // the effect driver
        g.players[0].hand = vec!["T-XCARD".into(), "T-XCARD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        {
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2 && i.stack().len() == 2),
                "the placement landed on the other Digimon"
            );
            assert_eq!(
                crate::effective_dp(c, &reg, 1),
                14_000,
                "Ouryumon (12000) gained +2000 from the board-wide observer"
            );
            assert!(
                crate::collect_modifiers(c, &reg, 1)
                    .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
                "Ouryumon can't be deleted by the OPPONENT's effects for the window"
            );
        }
        // [Once Per Turn]: a SECOND placement the same turn adds nothing.
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            14_000,
            "[Once Per Turn]: the second placement does not stack another +2000"
        );
    }

    // The "one of YOUR effects" gate, isolated from the [Your Turn] gate (review fix —
    // the old form put the placed card in the WRONG hand, so `Op::PlaceHandCardUnderAsDigivolution`
    // (which reads the HOST OWNER's hand) silently no-op'd and the test passed with the gate
    // deleted): ON p0's OWN TURN, an OPPONENT's triggered effect places p0's hand card under
    // p0's Digimon — a real placement (asserted), by the opponent (`by == 1`) — and must NOT
    // buff Ouryumon. Delete the `by != ctx.controller` half of the gate → this fails.
    #[test]
    fn opponent_effect_under_placement_does_not_buff() {
        // p0 [Main]: delete p0's own iid 9 (the trigger fodder).
        static OWN_DELETER: CardDef = CardDef {
            number: "T-ODEL",
            name: "OwnDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(9),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // p1 observer: [All Turns] when any Digimon is deleted, p1's EFFECT places the host
        // owner's (p0's) hand card 0 under p0's iid 2 — an opponent-driven placement resolving
        // DURING p0's turn (controller = p1, so `Event::UnderPlaced.by == 1`).
        static OPP_PLACER: CardDef = CardDef {
            number: "T-OPLC",
            name: "OppPlacermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::OnAnyDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlaceHandCardUnderAsDigivolution {
                                host: ctx.game.test_reference(2),
                                hand_index: 0,
                                bottom: true,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &X_CARD, &OWN_DELETER, &OPP_PLACER]);
        let mut g = base_game(); // p0's turn
        g.players[0].battle.push(inst(1, &["BT8-069"], false));
        g.players[0].battle.push(inst(2, &["T-BASE"], false)); // the placement host
        g.players[0].battle.push(inst(3, &["T-ODEL"], false)); // the trigger driver
        g.players[0].battle.push(inst(9, &["T-BASE"], false)); // the deletion fodder
        g.players[0].hand = vec!["T-XCARD".into()]; // the HOST OWNER's hand card that gets placed
        g.players[1].battle.push(inst(10, &["T-OPLC"], false)); // the opponent's observer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The placement REALLY happened (a silent no-op here would make the gate assertion
        // below prove nothing — the review lesson).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.stack().len() == 2),
            "the opponent's effect really placed the card under iid 2"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12_000,
            "an OPPONENT-driven placement (by == 1) on your turn does not fire the your-effect box"
        );
    }

    // Review fix (two-direction scope for the deletion immunity):
    // (a) inside the window, YOUR OWN effect can still delete Ouryumon (the card only bars the
    //     OPPONENT's effects) — revert the grant to the unscoped `DeletionByEffects` → (a) fails;
    // (b) the OPPONENT's effect deletion stays blocked.
    #[test]
    fn deletion_immunity_scoped_to_opponent_effects_only() {
        // p0 [Main]: delete p0's own iid 1 (an OWN-side effect deletion).
        static OWN_DELETER: CardDef = CardDef {
            number: "T-ODEL",
            name: "OwnDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // The under-placement driver (as in the buff test) so the immunity comes from the CARD.
        static PLACER: CardDef = CardDef {
            number: "T-PLC2",
            name: "Placermon2",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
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
                            crate::OpData::PlaceHandCardUnderAsDigivolution {
                                host: ctx.game.test_reference(2),
                                hand_index: 0,
                                bottom: true,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // (a) own-side deletion goes through.
        let reg = Registry::new(vec![&CARD, &BASE, &X_CARD, &OWN_DELETER, &PLACER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-069"], false));
        g.players[0].battle.push(inst(2, &["T-BASE"], false));
        g.players[0].battle.push(inst(3, &["T-PLC2"], false));
        g.players[0].battle.push(inst(4, &["T-ODEL"], false));
        g.players[0].hand = vec!["T-XCARD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 }); // grant the window via the card
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionByOpponentEffects)),
            "the window is live before the own-side deletion attempt"
        );
        let mut r = e.act(Action::ActivateMain { iid: 4 }); // own effect deletes Ouryumon
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 1),
            "(a) YOUR OWN effect still deletes Ouryumon inside the window"
        );
        // (b) the opponent's effect deletion is blocked (enforcement pinned with a seeded buff —
        // the grant type itself is pinned by (a) and the buff-test's modifier assertion).
        static OPP_DELETER: CardDef = CardDef {
            number: "T-XDEL",
            name: "OppDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg2 = Registry::new(vec![&CARD, &OPP_DELETER]);
        let mut g2 = base_game();
        g2.turn = 1; // the opponent acts
        g2.memory = -3;
        let mut me = inst(1, &["BT8-069"], false);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g2.players[0].battle.push(me);
        g2.players[1].battle.push(inst(10, &["T-XDEL"], false));
        let mut e2 = Engine::new(g2, &reg2);
        let mut r2 = e2.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r2 = e2.answer_choice(Answer::Bool(true));
        }
        assert!(
            e2.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "(b) the OPPONENT's effect deletion is blocked by the scoped immunity"
        );
    }

    // inherited [End of Attack]: under an [Alphamon]-named top, after attacking, the carrier unsuspends.
    #[test]
    fn inherited_unsuspends_when_top_is_alphamon() {
        let reg = Registry::new(vec![&CARD, &ALPHAMON_TOP, &OPP_WEAK]);
        let mut g = base_game();
        g.turn = 0;
        // iid 1: an [Alphamon] top OVER Ouryumon (the inherited box rides here). Attacks suspended.
        let mut atk = inst(1, &["BT8-069", "T-ALPHA"], false);
        atk.entered_turn = 0; // not summoning-sick
        g.players[0].battle.push(atk);
        g.players[1].battle.push(inst(10, &["T-OPPW"], true)); // a suspended target to attack
        let mut e = Engine::new(g, &reg);
        // Attacking suspends the attacker (§11-2-2); the [End of Attack] inherited then unsuspends it.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert!(
            !me.suspended,
            "[Alphamon] top → [End of Attack] unsuspended the carrier"
        );
    }

    // inherited gate: a NON-[Alphamon] top → the [End of Attack] box does nothing (stays suspended).
    #[test]
    fn inherited_no_unsuspend_when_top_not_alphamon() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP_WEAK]);
        let mut g = base_game();
        g.turn = 0;
        // iid 1: a plain (non-Alphamon) top over Ouryumon.
        let mut atk = inst(1, &["BT8-069", "T-BASE"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(inst(10, &["T-OPPW"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert!(
            me.suspended,
            "non-[Alphamon] top → the carrier stays suspended after attacking"
        );
    }

    // §15-7-5 (ruling 99): with an [X-Antibody] card to place the gate is offered even when every
    // opponent Digimon is out of the ≤7 play-cost scope. Opting in really places the card, the
    // delete half finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_place_gate_is_offered_with_only_out_of_range_targets() {
        let reg = Registry::new(vec![&CARD, &BASE, &X_CARD, &OPP_BIG]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT8-069".into(), "T-XCARD".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3];
        g.players[1].battle.push(inst(11, &["T-OPP8"], false)); // only a cost-8 foe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.intent == PickIntent::MayActivate)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo if d.prompt.intent == PickIntent::MayActivate => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("オウリュウモン");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-XCARD"),
            "the cost really was paid — the [X-Antibody] card is the bottom digivolution card"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-8 foe is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
