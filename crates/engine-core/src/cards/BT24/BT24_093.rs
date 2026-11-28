//! BT24-093 Temple of Beginnings（はじまりの神殿） — Option / Yellow / play cost 2 / [Iliad]·[TS].
//! [Effect]
//!   [Main] Add your top security card to the hand and ＜Recovery +1 ≪Deck≫＞. Then, place this
//!     card in the battle area.
//!   [All Turns] When your security stack is removed from, ＜Delay＞.
//!     ・You may place the top stacked card of any of your Digimon with [Aegiochusmon] or
//!       [Jupitermon] in their names as the top security card.
//! [Security] [Security] You may play 1 [Aegiomon] or [Elecmon] from your hand or trash without
//!   paying the cost.
//!
//! References: Q5692, Q5693, Q5694, Q5695, §13, §15-16.

use crate::card_query::catalog::bt24_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_093::DELAY_GATE;
use crate::decision::prompt::catalog::bt24_093::HOST_PICK;
use crate::decision::prompt::catalog::bt24_093::SEC_GATE;

/// "1 [Aegiomon] or [Elecmon]" — the [Security] play target (name-exact, alias-aware).
fn aegiomon_or_elecmon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_AEGIOMON.matches(&d) || query::NAME_EXACT_ELECMON.matches(&d)
}

/// effect[0] `[Main]`: top security → hand, ＜Recovery +1≪Deck≫＞, then place this Option.
fn main_recover_place(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // Q5692: the add half no-ops with 0 security; ＜Recovery＞ + the placement still proceed.
    if let Some(top) = ctx.game.security_len(p).checked_sub(1) {
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![top],
        });
    }
    ops.push(Op::ToSecurityFromDeck { player: p, n: 1 });
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// Hosts: your [Aegiochusmon]/[Jupitermon]-named Digimon WITH stacked cards (Q5695: a lone
/// card is not "stacked cards" — stack ≥ 2).
fn delay_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            (ctx.matches_name(iid, &query::NAME_CONTAINS_AEGIOCHUSMON)
                || ctx.matches_name(iid, &query::NAME_CONTAINS_4))
                && common::digivolution_card_count(ctx.game, iid) >= 1
        })
        .collect()
}

/// effect[1] `[All Turns]` triggered ＜Delay＞: when YOUR security stack is removed from — trash
/// this Option, then place a named host's active top card as your top security card.
const DELAY_TOP_TO_SECURITY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
            return false;
        };
        if !players.contains(&ctx.controller) {
            return false; // "YOUR security stack"
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // §15-7-5: the host pool is read in the continuation; the §16-17 trash cost is always payable,
        // so the gate is offered whenever the same-turn lock is clear.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the host pool is read, and chosen from, on the post-cost board.
            let cands = delay_hosts(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(host) = ctx
                .pick_from_iids_prompt(cands, 0, 1, &HOST_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::TopCardToSecurity { iid: host }]))
        }),
    }),
};

/// effect[2] `[Security]`: optional gated free play of 1 [Aegiomon]/[Elecmon] (hand or trash).
fn security_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        aegiomon_or_elecmon,
        &SEC_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT24-093",
    name: "はじまりの神殿",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::ILIAD, crate::TypeTrait::TS],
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
                "[Main] Add your top security card to the hand and ＜Recovery +1 ≪Deck≫＞. Then, place this card in the battle area.",
                "【メイン】自分のセキュリティを上から1枚手札に加え、≪リカバリー+1《デッキ》≫。その後、このカードをバトルエリアに置く。",
                "【主要】從我方安全區最上面將1張卡片加入手牌、《復活+1《卡組》》。之後，將這張卡片放置在戰鬥區。",
                "【主要】将我方安防区最上方的1张卡牌加入手牌，并《恢复+1〈卡组〉》。此后，将此卡牌置于战斗区。",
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
                "[Security] You may play 1 [Aegiomon] or [Elecmon] from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、「アイギオモン」/「エレキモン」1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張「埃癸奧獸」/「艾力獸」不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张“埃癸奥兽”/“艾力兽”。",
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
                "[All Turns] When your security stack is removed from, ＜Delay＞.・You may place the top stacked card of any of your Digimon with [Aegiochusmon] or [Jupitermon] in their names as the top security card.",
                "【お互いのターン】自分のセキュリティが減ったとき、≪ディレイ≫。・名称に「アイギオテュースモン」/「ユピテルモン」を含む自分のデジモンに重ねられているカードを上から1枚セキュリティの上に置ける。",
                "【雙方回合】我方安全區卡片減少時，《延遲》。・可將1張疊放在我方名稱包含「埃癸奧都斯獸」/「朱庇特獸」的數碼寶貝最上面的卡片放置在安全區上面。",
                "【双方的回合】当我方的安防卡牌减少时，《延迟》。\n·可以将重叠在我方名称中包含“埃癸奥都斯兽”/“朱庇特兽”的数码宝贝最上方的1张卡牌置于安防区最上方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_recover_place(ctx),
        }),
        Effect::staged(
            When::WhenSecurityRemoved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_TOP_TO_SECURITY_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AEGIO: CardDef = CardDef {
        number: "T-AEG",
        name: "アイギオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static AEGIOCHUS: CardDef = CardDef {
        number: "T-AGC",
        name: "アイギオテュースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A test card whose [Main] trashes p0's top security (the removal-trigger driver).
    static MILL: CardDef = CardDef {
        number: "T-MILL",
        name: "Millmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: top security to hand + <Recovery +1> + placed in battle (Q5692 halves independent).
    #[test]
    fn main_adds_top_security_recovers_and_places() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // yellow §4-22 field card
        g.players[0].hand = vec!["BT24-093".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down(("T-FILL".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the top security card was added to hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "＜Recovery +1＞ refilled from the deck"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the recovery came off the deck top"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-093")),
            "the Option placed in battle"
        );
    }

    // ＜Delay＞ on a security removal: trash the Option and peel the [Aegiochusmon]'s active top
    // onto the security top (the under-card remains on the field, Q5694/Q5695).
    #[test]
    fn delay_places_named_top_card_on_security() {
        for take in [true, false] {
            let reg = Registry::new(vec![&CARD, &AEGIO, &AEGIOCHUS, &MILL, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &["BT24-093"]).with_effect_placement()); // placed a previous turn
            g.players[0].battle.push(inst(2, &["T-AEG", "T-AGC"])); // Aegiochusmon w/ 1 under-card
            g.players[0].battle.push(inst(3, &["T-MILL"])); // the removal driver
            g.players[0].security = vec![SecCard::down(("T-FILL".to_string()).into())];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 3 });
            let mut saw_benefit = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                if e.decision().expect("d").prompt.label.as_ref() == Some(&HOST_PICK) {
                    saw_benefit = true;
                    assert!(e.game().players[0].trash.iter().any(|x| x == "BT24-093"));
                    if !take {
                        r = e.answer_choice(Answer::Iids(vec![]));
                        continue;
                    }
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert!(saw_benefit);
            assert_ne!(r, StepResult::AwaitDecision);
            let c = e.committed();
            if !take {
                assert_eq!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .expect("host")
                        .stack(),
                    vec!["T-AEG".to_string(), "T-AGC".to_string()]
                );
                assert!(c.players[0].security.is_empty());
                assert!(c.players[0].trash.iter().any(|x| x == "T-FILL"));
                continue;
            }

            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 1),
                "the ＜Delay＞ trashed the Option"
            );
            let host = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("host survives");
            assert_eq!(
                host.stack(),
                vec!["T-AEG".to_string()],
                "the host de-formed to its under-card (the top left)"
            );
            // Security: the milled stack was emptied then the peeled top landed on top (face down).
            assert_eq!(c.players[0].security.len(), 1);
            assert_eq!(
                c.players[0].security[0].card, "T-AGC",
                "the peeled top is the new top"
            );
            assert!(
                !c.players[0].security[0].faceup,
                "placed face down (§3-1-3-5)"
            );
        }
    }

    // §15-7-4/-5 + Q5695: a LONE named Digimon is not a candidate, yet the gate is still offered;
    // answering yes really trashes the Option and the placement is simply skipped.
    // Q5695 / §4-7-9: a Digimon whose only digivolution card is face-down is not "stacked" — its
    // top cannot go to security without deleting it, so it is not a host.
    // A face-down card under the top counts as a stacked card (§4-3-2), so the Digimon is a host
    // (Q5695 only excludes a lone card). Peeling its top leaves a face-down top, which the next
    // rule check trashes with the pile (§17-1-3-2-4).
    #[test]
    fn a_digimon_over_a_face_down_card_is_a_delay_host_and_then_leaves_by_rule() {
        let reg = Registry::new(vec![&CARD, &AEGIOCHUS, &MILL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-093"]).with_effect_placement());
        g.players[0]
            .battle
            .push(inst(2, &["T-AGC"]).with_facedown_digivolution(vec!["T-FILL".into()]));
        g.players[0].battle.push(inst(3, &["T-MILL"]));
        g.players[0].security = vec![SecCard::down(("T-FILL".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&2),
                        "the Digimon over a face-down card is a host"
                    );
                    offered = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(offered, "the host pick was asked");
        let c = e.committed();
        assert!(
            c.players[0]
                .security
                .iter()
                .any(|s| s.card == "T-AGC" && !s.faceup),
            "the peeled top is the new face-down security card: {:?}",
            c.players[0].security
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "a pile whose top is face down is trashed by the rule check"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the face-down card went to the trash face up: {:?}",
            c.players[0].trash
        );
    }

    #[test]
    fn the_delay_gate_is_offered_without_stacked_cards() {
        let reg = Registry::new(vec![&CARD, &AEGIOCHUS, &MILL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-093"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-AGC"])); // a LONE Aegiochusmon (no under-cards)
        g.players[0].battle.push(inst(3, &["T-MILL"]));
        g.players[0].security = vec![SecCard::down(("T-FILL".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate was offered with no eligible host");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option was trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1),
            "the lone named Digimon was never peeled (Q5695)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security]: the revealed card's box plays an [Aegiomon] from the hand for free.
    #[test]
    fn security_box_plays_aegiomon_free() {
        let reg = Registry::new(vec![&CARD, &AEGIO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].hand = vec!["T-AEG".into()];
        g.players[1].security = vec![SecCard::down(("BT24-093".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AEG")),
            "the defender played [Aegiomon] from hand for free"
        );
    }
}
