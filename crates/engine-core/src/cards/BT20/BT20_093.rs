//! BT20-093 Unleash the Dragon Gene（竜因子の解放） — Option / Red / play cost 2.
//! [Effect]
//!   [Main] You may play 1 Digimon card with [Dracomon] or [Examon] in its text from your hand with the
//!     play cost reduced by 3. Then, place this card in the battle area.
//!   [All Turns] When any of your Digimon with [Dracomon] or [Examon] in their texts would leave the
//!     battle area other than in battle, ＜Delay＞.
//!     ・2 of your Digimon may DNA digivolve into [Examon] in the hand.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 Digimon card with [Dracomon] in its name from your hand or trash
//!     without paying the cost. Then, place this card in the battle area.
//!
//! References: Q4433, Q4434, Q4435, Q4436, §16-17, §7-1-3.

use crate::card_query::catalog::bt20_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_093::DELAY_GATE;
use crate::decision::prompt::catalog::bt20_093::DELAY_SET_PROMPT;
use crate::decision::prompt::catalog::bt20_093::MAIN_PICK;
use crate::decision::prompt::catalog::bt20_093::SEC_GATE;

/// "a Digimon card with [Dracomon] in its name" — the [Security] play-from-zone predicate.
fn dracomon_named_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
}

/// `(hand index, card)` for every DNA-capable [Examon]-name Digimon card in the controller's hand.
fn dna_examon_hand_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && !d.dna().is_empty()
                    && query::PRINTED_2.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// effect[0] on-use `[Main]`: optionally play a [Dracomon]/[Examon]-in-text Digimon for cost −3,
/// then ALWAYS place this Option in the battle area.
fn main_use(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::bt20_093::TEXT_DRACOMONEXAMON.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&(index, _)) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &MAIN_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
        {
            ops.push(Op::PlayCardFromZone {
                payment: Payment::PrintedCost { discount: 3 },
                player: p,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    // "Then, place this card in the battle area" — unconditional (§16-17).
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// effect[1] `[All Turns]` ＜Delay＞ board observer: when one of your [Dracomon]/[Examon]-in-text
/// Digimon would leave OTHER THAN IN BATTLE, optionally DNA digivolve 2 of your Digimon into [Examon].
const DELAY_DNA_INTO_EXAMON_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| {
            (!m.battle)
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && (d.is_digimon
                            && crate::card_query::catalog::bt20_093::TEXT_DRACOMONEXAMON
                                .matches_event(d))
                })
        }) {
            return false;
        }
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|i| i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the DNA target and sources are read, and chosen, on the board the
            // cost left behind.
            let hand_cands = dna_examon_hand_slots(ctx);
            if hand_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
                DnaTargetSlot {
                    zone: CardZone::Hand,
                    candidates: hand_cands,
                },
                DnaSourceSlots::pool(ctx.all_digimons(Filter::your_digimon())),
                None,
                &DELAY_SET_PROMPT,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            }]))
        }),
    }),
};

/// effect[2] `[Security]`: optionally play 1 [Dracomon]-name Digimon from hand or trash for free,
/// then ALWAYS place this Option in the battle area.
fn security(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        dracomon_named_digimon,
        &SEC_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-093",
    name: "竜因子の解放",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 Digimon card with [Dracomon] or [Examon] in its text from your hand with the play cost reduced by 3. Then, place this card in the battle area.",
                "【メイン】自分の手札から、「ドラコモン」/「エグザモン」の記述があるデジモンカード1枚を支払う登場コスト-3で登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌中，1張有記載「天龍獸」/「艾克薩獸」的數碼寶貝卡耗費登場消耗值-3即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌中，以需支付的登场费用-3登场1张记述有“龙仔兽”/“艾可萨兽”的数码宝贝卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Digimon card with [Dracomon] in its name from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【セキュリティ】自分の手札/トラッシュから、名称に「ドラコモン」を含むデジモンカード1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【安全區】從我方手牌/廢卡區中，1張名稱包含「天龍獸」的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张名称中包含“龙仔兽”的数码宝贝卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon with [Dracomon] or [Examon] in their texts would leave the battle area other than in battle, ＜Delay＞.・2 of your Digimon may DNA digivolve into [Examon] in the hand.",
                "【お互いのターン】「ドラコモン」/「エグザモン」の記述がある自分のデジモンがバトル以外でバトルエリアを離れるとき、≪ディレイ≫。・自分のデジモン2体で手札の「エグザモン」にジョグレス進化できる。",
                "【雙方回合】我方有記載「天龍獸」/「艾克薩獸」的數碼寶貝因對戰以外的原因即將離開戰鬥區時，《延遲》。・可將我方2隻數碼寶貝合體進化成手牌中的「艾克薩獸」。",
                "【双方的回合】当我方记述有“龙仔兽”/“艾可萨兽”的数码宝贝因战斗以外的方式将要离开战斗区时，《延迟》。\n·可以将我方2只数码宝贝合步进化成手牌中的“艾可萨兽”。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_use(ctx),
        }),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_DNA_INTO_EXAMON_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 [Dracomon]-named Digimon (in text via name) — the [Main]/[Security] play target + a
    // valid DNA source.
    static DRACOMON: CardDef = CardDef {
        number: "T-DRAC",
        name: "ドラコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.6 [Examon] DNA-capable hand card (two Lv.5 sources, cost 0).
    static EXAMON: CardDef = CardDef {
        number: "T-EXAM",
        name: "エグザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: None,
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: None,
                level: Some(5),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // A Lv.5 [Examon]-in-text Digimon (the DNA sources + the would-leave trigger).
    static EX5: CardDef = CardDef {
        number: "T-EX5",
        name: "エグザモンish",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A plain Digimon (no [Dracomon]/[Examon] in text) — never a trigger / play target.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &DRACOMON, &EXAMON, &EX5, &PLAIN, &FILL])
    }

    // [Main]: play the [Dracomon]-in-text Digimon for cost −3, then the Option lands in the battle area.
    #[test]
    fn main_plays_dracomon_discounted_and_places_self() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PLN"])); // a red field card for the §4-22 colour req
        g.players[0].hand = vec!["BT20-093".into(), "T-DRAC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DRAC")),
            "the [Dracomon] was played"
        );
        // memory 10 − 2 (use) − (5 − 3) (Dracomon's discounted cost) = 6.
        assert_eq!(c.memory, 6, "use 2 + (5 − 3) play cost paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-093")),
            "the Option was placed in the battle area"
        );
    }

    // [All Turns] ＜Delay＞: a non-battle leave of an [Examon]-in-text Digimon → trash the Option +
    // DNA digivolve 2 of your Digimon into [Examon] in hand.
    #[test]
    fn delay_dna_into_examon_on_non_battle_leave() {
        let mut g = Game::new();
        g.turn = 0; // our turn — we delete our own Digimon by effect (a non-battle leave)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        // The placed Option (entered a previous turn → §16-17 lock cleared) + 2 Lv.5 DNA sources.
        g.players[0]
            .battle
            .push(inst(1, &["BT20-093"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-EX5"])); // the would-leave [Examon]-in-text Digimon
        g.players[0].battle.push(inst(3, &["T-EX5"])); // the other DNA source
        g.players[0].hand = vec!["T-EXAM".into()]; // the DNA target
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // the §8-2 DNA draw
        // A controller-side deleter effect would normally drive this; instead use an Op::Delete via a
        // small effect-carrying Digimon. Simpler: drive a real non-battle leave by deleting iid 2 with
        // an effect. We trigger via a `[Main]` deleter helper card.
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &DRACOMON, &EXAMON, &EX5, &PLAIN, &FILL, &DELETER,
        ]);
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards { selected, .. } => {
                    e.answer_choice(Answer::Indices(selected))
                }
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                // The one DNA window: the hand [Examon] target + the two T-EX5 sources.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-EXAM",
                    &["T-EX5", "T-EX5"],
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ DNA gate was offered on a non-battle leave"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EXAM")),
            "the 2 Digimon DNA digivolved into [Examon] (the leaver consumed as material, Q4436)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT20-093"),
            "the ＜Delay＞ cost trashed the Option"
        );
    }

    // §15-7-5: with no [Examon] in hand to DNA digivolve into, the ＜Delay＞ gate is still offered and
    // saying yes really trashes the Option (the §16-17 cost).
    #[test]
    fn the_delay_gate_is_offered_with_no_examon_in_hand() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &DRACOMON, &EXAMON, &EX5, &PLAIN, &FILL, &DELETER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-093"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-EX5"])); // the would-leave [Examon]-in-text Digimon
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[0].hand = vec!["T-FILL".into()]; // no [Examon] to DNA into
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT20-093"),
            "the ＜Delay＞ cost was really paid (the Option was trashed)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EXAM")),
            "nothing DNA digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: play 1 [Dracomon] from hand for free, then place the Option in the battle area.
    #[test]
    fn security_plays_dracomon_free_and_places() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PLN"])); // p0 attacks p1
        g.players[1].security = vec!["BT20-093".into()];
        g.players[1].hand = vec!["T-DRAC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SEC_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DRAC")),
            "the [Dracomon] was played for free from hand"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-093")),
            "the Option was placed in p1's battle area"
        );
    }
}
