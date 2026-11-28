//! BT24-099 Super Hacking（超ハッキング） — Option / Purple / play cost 3 / [Appmon].
//! [Effect]
//!   While you have an [Appmon] trait Digimon or Tamer on the field, you can ignore this card's
//!     color requirements.
//!   [Main] By trashing 1 [Appmon] trait card from your hand, ＜Draw 2＞. Then, place this card in
//!     the battle area.
//!   [All Turns] When Digimon are deleted, ＜Delay＞.
//!     ・You may link 1 [Appmon] trait Digimon card from your trash to 1 of your Digimon without
//!       paying the cost.
//! [Security] [Security] Place this card in the battle area.
//! Q&A: Q5711, Q5712.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_099::COST_GATE;
use crate::decision::prompt::catalog::bt24_099::COST_PICK;
use crate::decision::prompt::catalog::bt24_099::DELAY_CARD;
use crate::decision::prompt::catalog::bt24_099::DELAY_GATE;
use crate::decision::prompt::catalog::bt24_099::DELAY_HOST;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt24_099::TRAIT_EXACT_1.matches(card)
}

/// "1 [Appmon] trait card" — any card type (the [Main] hand-trash cost).
fn appmon_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt24_099::TRAIT_EXACT_1.matches(&d)
}
/// An [Appmon]-trait Digimon card (the ＜Delay＞ link candidate).
fn appmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && appmon_card(d)
}

/// effect[0] `[Main]`: by trashing 1 [Appmon] hand card → ＜Draw 2＞, then place this Option
/// (the placement is inside the paid-cost branch, Q5711).
const MAIN_COST_DRAW_PLACE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| appmon_card(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![
            Op::Draw { player: p, n: 2 },
            Op::PlaceThisOptionInBattle,
        ]))
    }),
});

/// Trash [Appmon] Digimon cards that CAN link onto one of your Digimon (must have a ＜Link＞ box
/// + meet its condition — the single legality source, Q4968 family / Q5712 timing natural).
fn linkable_trash_cards(ctx: &Ctx) -> Vec<usize> {
    let p = ctx.controller;
    let hosts = ctx.all_digimons(Filter::your_digimon());

    ctx.game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(appmon_digimon)
                && hosts.iter().any(|h| ctx.link_condition_ok(c, p, h))
        })
        .map(|(i, _)| i)
        .collect()
}

/// effect[1] `[All Turns]` triggered ＜Delay＞: when Digimon are deleted (either side) — trash
/// this Option then optionally link 1 [Appmon] Digimon card from the trash to 1 of your Digimon.
const DELAY_LINK_FROM_TRASH_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !ctx
            .event
            .deletions()
            .iter()
            .any(|m| m.facts.as_ref().is_some_and(|f| f.is_digimon))
        {
            return false;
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

        // §15-7-5: the trash link candidates are read in the continuation; the §16-17 trash cost is
        // always payable, so the gate is offered whenever the same-turn lock is clear.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: trash and hosts are read on the post-cost board.

            let trash_cands = linkable_trash_cards(ctx);
            let opts: Vec<CardId> = trash_cands
                .iter()
                .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                .collect();
            let Some(trash_idx) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DELAY_CARD)?
                .first()
                .and_then(|&j| trash_cands.get(j).copied())
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(card) = ctx.game.trash(p).get(trash_idx).cloned() else {
                return Ok(Outcome::Nothing);
            };
            let valid_hosts: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|h| ctx.link_condition_ok(&card, p, h))
                .collect();
            let Some(host) = ctx
                .pick_from_iids_prompt(valid_hosts, 1, 1, &DELAY_HOST)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
                host,
                source: LinkCardSource::Trash(trash_idx),
                payment: Payment::WithoutPaying,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-099",
    name: "超ハッキング",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::APPMON],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
            ),
        },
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
                "[Main] By trashing 1 [Appmon] trait card from your hand, ＜Draw 2＞. Then, place this card in the battle area.",
                "【メイン】自分の手札から、特徴に「アプモン」を持つカード1枚を破棄することで、≪2ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌中，廢除1張擁有「APP獸」特徵的卡片，《2抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】可从我方的手牌中，丢弃1张拥有“应用兽”特征的卡牌，并《抽2张卡》。此后，将此卡牌置于战斗区。",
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
                "[All Turns] When Digimon are deleted, ＜Delay＞.・You may link 1 [Appmon] trait Digimon card from your trash to 1 of your Digimon without paying the cost.",
                "【お互いのターン】デジモンが消滅したとき、≪ディレイ≫。・自分のトラッシュから、特徴に「アプモン」を持つデジモンカード1枚を自分のデジモン1体にコストを支払わずにリンクできる。",
                "【雙方回合】數碼寶貝消滅時，《延遲》。・從我方廢卡區中，1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值即可與我方1隻數碼寶貝連線。",
                "【双方的回合】当数码宝贝被消灭时，《延迟》。\n·可以从我方的废弃区中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与我方的1只数码宝贝链接。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_COST_DRAW_PLACE_STAGES,
        }),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_LINK_FROM_TRASH_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APPMON: CardDef = CardDef {
        number: "T-APP",
        name: "ガッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // An [Appmon] Digimon LINK card (host must have the [Appmon] trait).
    static LINKCARD: CardDef = CardDef {
        number: "T-LNK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 2000,
        ..CardDef::EMPTY
    };
    // A test card whose [Main] deletes the opponent's Digimon at iid 10 (the trigger driver).
    static KILL: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: pay the [Appmon]-card cost → draw 2 AND place in battle.
    #[test]
    fn main_paid_cost_draws_and_places() {
        let reg = Registry::new(vec![&CARD, &APPMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-APP"])); // Appmon on field → colour waiver
        g.players[0].hand = vec!["BT24-099".into(), "T-APP".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
            c.players[0].trash.iter().any(|x| x == "T-APP"),
            "the cost card was trashed"
        );
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 2＞ resolved");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-099")),
            "the Option placed in battle"
        );
    }

    // Q5711: declining the "by" cost skips the draw AND the placement (the Option is trashed).
    #[test]
    fn main_declined_cost_no_draw_no_placement() {
        let reg = Registry::new(vec![&CARD, &APPMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-APP"]));
        g.players[0].hand = vec!["BT24-099".into(), "T-APP".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the cost
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3, "no draw");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-099")),
            "no battle-area placement (Q5711)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT24-099"),
            "the used Option fell to the §9-1-5 trash"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP"),
            "the hand card stayed"
        );
    }

    // ＜Delay＞: a deletion (either side) → trash the Option and link the trash [Appmon] link card
    // to your [Appmon] Digimon for free (the link DP lands).
    #[test]
    fn delay_links_appmon_from_trash_on_deletion() {
        for take in [true, false] {
            let reg = Registry::new(vec![&CARD, &APPMON, &LINKCARD, &KILL, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &["BT24-099"]).with_effect_placement()); // placed a previous turn
            g.players[0].battle.push(inst(2, &["T-APP"])); // the link host
            g.players[0].battle.push(inst(3, &["T-KILL"])); // the deletion driver
            g.players[0].trash = vec!["T-LNK".into()];
            g.players[1].battle.push(inst(10, &["T-FILL"])); // the deletion victim
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 3 });
            let mut saw_benefit = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                if e.decision().expect("d").prompt.label.as_ref() == Some(&DELAY_CARD) {
                    saw_benefit = true;
                    assert!(e.game().players[0].trash.iter().any(|x| x == "BT24-099"));
                    if !take {
                        r = e.answer_choice(Answer::Indices(vec![]));
                        continue;
                    }
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                assert!(c.players[0].trash.iter().any(|x| x == "T-LNK"));
                assert!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .expect("host")
                        .links()
                        .is_empty()
                );
                assert_eq!(crate::effective_dp(c, &reg, 2), 3000);
                assert_eq!(c.memory, 5);
                assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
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
                .expect("host");
            assert_eq!(
                host.links(),
                vec!["T-LNK".to_string()],
                "the trash card linked to the host"
            );
            assert!(
                c.players[0].trash.iter().all(|x| x != "T-LNK"),
                "it left the trash"
            );
            assert_eq!(crate::effective_dp(c, &reg, 2), 5000, "3000 + 2000 link DP");
        }
    }

    // §15-7-4/-5: an empty trash → no link candidate, yet the gate is still offered; answering yes
    // really trashes the Option and the link is simply skipped.
    #[test]
    fn the_delay_gate_is_offered_with_an_empty_trash() {
        let reg = Registry::new(vec![&CARD, &APPMON, &LINKCARD, &KILL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT24-099"]).with_effect_placement()); // placed a previous turn
        g.players[0].battle.push(inst(2, &["T-APP"]));
        g.players[0].battle.push(inst(3, &["T-KILL"]));
        g.players[1].battle.push(inst(10, &["T-FILL"])); // the deletion victim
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
        assert!(saw_gate, "the gate was offered with nothing to link");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option was trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.links().is_empty()),
            "nothing was linked"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security]: the revealed card places itself in the battle area.
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].security = vec![SecCard::down(("BT24-099".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-099")),
            "the security Option placed itself in the DEFENDER's battle area"
        );
        assert!(c.players[1].trash.is_empty(), "not trashed by the check");
    }
}
