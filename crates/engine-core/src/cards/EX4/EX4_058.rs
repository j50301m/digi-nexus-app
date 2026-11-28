//! EX4-058 Ravemon（レイヴモン） — Digimon / Purple / Lv.6 / DP 11000 / play 11 / Mega / Vaccine / [Cyborg].
//! Digivolve: Purple Lv.5: Cost 3.
//! [Effect]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//!   [End of Attack] By deleting this Digimon that has a digivolution card with [Bird] or [Avian] in
//!     one of its traits, at the next end of your opponent's turn, play 1 [Ravemon] from your trash
//!     without paying the cost.
//!   [On Deletion] If your opponent has 8 or more cards in their hand, they trash 1 card in their
//!     hand. Then, if your opponent has 7 or fewer cards in their hand, they add the top card of
//!     their security stack to their hand.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3499 — for the [On Deletion], the OPPONENT chooses which of their own hand cards to trash.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_058::OPP_TRASH_PICK;
use crate::decision::prompt::catalog::ex4_058::SCHEDULE_GATE;

/// Whether `iid` has a digivolution card (under the top) matching 「特徴に「鳥」を含むカード」.
fn has_bird_avian_under(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| crate::card_query::catalog::ex4_058::TRAIT_CONTAINS_1.matches(&d))
}

static END_OF_ATTACK_SCHEDULE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if !has_bird_avian_under(ctx, me) {
            return false; // the §15-7 cost needs a [Bird]/[Avian] under-card
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SCHEDULE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|_ctx, _| {
            Ok(Outcome::Sequence(vec![Op::ScheduleFuturePlay {
                card: "レイヴモン".to_string(),
                from_zones: vec![Zone::Trash],
                mandatory: true,
            }]))
        }),
    }),
};

fn on_deletion(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let hand_len = ctx.game.hand_len(opp);
    let mut ops: Vec<Op> = Vec::new();
    // "If your opponent has 8 or more cards in their hand, they trash 1 card" (mandatory, they choose).
    if hand_len >= 8 {
        let picks = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 1, 1, &OPP_TRASH_PICK)?;
        if let Some(&idx) = picks.first() {
            ops.push(Op::TrashFromHand {
                player: opp,
                indices: vec![idx],
            });
        }
    }
    // "Then, if your opponent has 7 or fewer cards in their hand, they add the top card of their
    // security stack to their hand." : counted on the hand the trash really left, and the
    // security TOP index read at the same moment, rather than `hand_len - (did I emit a trash?)`.
    if ops.is_empty() {
        return opp_hand_seven_or_fewer(ctx, opp); // no trash to run — an empty step 1 is just step 2
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        opp_hand_seven_or_fewer(ctx, opp)
    }))
}

/// "Then, if your opponent has 7 or fewer cards in their hand, they add the top card of their
/// security stack to their hand" — both the count and the security index read live.
fn opp_hand_seven_or_fewer(ctx: &Ctx, opp: Pid) -> RunResult {
    if ctx.game.hand_len(opp) > 7 {
        return Ok(Outcome::Nothing);
    }
    let Some(top) = ctx.game.security_len(opp).checked_sub(1) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: opp,
        zone: CardZone::Security,
        indices: vec![top],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-058",
    name: "レイヴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Jamming],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] By deleting this Digimon that has a digivolution card with [Bird] or [Avian] in one of its traits, at the next end of your opponent’s turn, play 1 [Ravemon] from your trash without paying the cost.",
                "【アタック終了時】特徴に「鳥」を含むカードを進化元に持つこのデジモンを消滅させることで、次の相手のターン終了時、自分のトラッシュから、「レイヴモン」1枚をコストを支払わずに登場させる。",
                "【攻擊結束時】消滅持有的進化元中含有「鳥」特徵卡片的此數碼寶貝，在下一個對方回合結束時，從我方廢卡區中，1張「鴉神獸」不需耗費消耗值即可登場。",
                "【攻击结束时】可消灭进化源中存在特征中包含“鸟”的卡牌的此数码宝贝，当下个对方的回合结束时，可以从我方的废弃区中，不支付费用登场1张“渡鸦兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If your opponent has 8 or more cards in their hand, they trash 1 card in their hand. Then, if your opponent has 7 or fewer cards in their hand, they add the top card of their security stack to their hand.",
                "【消滅時】相手の手札が8枚以上なら、相手は相手の手札を1枚破棄する。その後、相手の手札が7枚以下なら、相手は相手のセキュリティを上から1枚手札に加える。",
                "【消滅時】若對方手牌8張以上時，對方廢除對方手牌1張。之後，若對方手牌7張以下時，對方從對方安全區最上面將1張卡片加入手牌。",
                "【消灭时】若对方持有8张或更多手牌，则对方丢弃其1张手牌。此后，若对方持有的手牌不多于7张，则对方将其安防区最上方的1张卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_ATTACK_SCHEDULE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIRD5: CardDef = CardDef {
        number: "T-BIRD5",
        name: "Birdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter of iid 1 (drives the [On Deletion] on p1's turn).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // When the schedule comes due, a 「登場させる」 play happens without a "you may" question.
    fn drain_scheduled_ravemon(mandatory: bool) -> (bool, bool) {
        let reg = Registry::new(vec![&CARD, &BIRD5, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn: its end is when the schedule fires
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].trash = vec!["EX4-058".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        g.pending_future_play.push(crate::state::FuturePlay {
            by: None,
            controller: 0,
            when_turn_count: 5,
            card: "レイヴモン".to_string(),
            from_zones: vec![Zone::Trash],
            mandatory,
            source: Some("EX4-058".to_string()),
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut asked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    asked = true;
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("EX4-058"));
        (asked, played)
    }

    #[test]
    fn a_mandatory_schedule_plays_without_asking() {
        assert_eq!(drain_scheduled_ravemon(true), (false, true));
    }

    #[test]
    fn an_optional_schedule_still_asks() {
        assert_eq!(drain_scheduled_ravemon(false), (true, false));
    }

    // [End of Attack]: delete self (has a [Bird] under-card), scheduling a future [Ravemon] play.
    #[test]
    fn end_of_attack_schedules_future_ravemon() {
        let reg = Registry::new(vec![&CARD, &BIRD5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 20;
        let mut atk = inst(1, &["T-BIRD5", "EX4-058"]);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[0].trash = vec!["EX4-058".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Ravemon deleted as the cost"
        );
        assert!(
            c.pending_future_play.iter().all(|fp| fp.mandatory),
            "「登場させる」: the scheduled play is not a may"
        );
        assert!(
            !c.pending_future_play.is_empty(),
            "a future [Ravemon] play was scheduled"
        );
    }

    // [On Deletion] at an 8-card opponent hand: they trash 1 (→ 7), then add their top security.
    #[test]
    fn on_deletion_trashes_then_adds_security() {
        let reg = Registry::new(vec![&CARD, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn: p1 deletes p0's Ravemon by effect
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-058"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        g.players[1].hand = vec!["T-FILL".into(); 8]; // exactly 8
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // 8 → trash 1 → 7 hand cards, then +1 security card added → 8 hand cards net.
        assert_eq!(
            c.players[1].hand.len(),
            8,
            "trashed 1 (8→7) then added the top security (7→8)"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the top security card was moved to hand"
        );
    }

    // A 9-card hand trashes to 8 → NOT ≤7 → no security add.
    #[test]
    fn on_deletion_nine_cards_no_security_add() {
        let reg = Registry::new(vec![&CARD, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-058"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        g.players[1].hand = vec!["T-FILL".into(); 9];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            8,
            "9 → trashed 1 → 8 (no security add)"
        );
        assert_eq!(c.players[1].security.len(), 1, "security untouched");
    }
}
