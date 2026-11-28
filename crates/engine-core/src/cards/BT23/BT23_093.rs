//! BT23-093 Big Bang Punch!（ドッカンパンチ！） — Option / Blue / play cost 2 / [Appmon].
//! [Effect]
//!   While you have a Digimon or Tamer with the [Appmon] trait on the field, you can ignore this
//!     card's color requirements.
//!   [Main] ＜Draw 1＞. Then, place this card in the battle area.
//!   [All Turns] When any of your [Appmon] trait Digimon suspend, ＜Delay＞.
//!     ・You may link 1 [Appmon] trait Digimon card from your hand to 1 of those Digimon without
//!       paying the cost.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Place this card in the battle area.
//! Q&A: Q5366, Q5367.

use crate::card_query::catalog::bt23_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_093::DELAY_GATE;
use crate::decision::prompt::catalog::bt23_093::HOST_PICK;
use crate::decision::prompt::catalog::bt23_093::LINK_PICK;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt23_093::TRAIT_EXACT_APPMON.matches(card)
}

/// An [Appmon]-trait Digimon card (the hand link candidate; Q5367's ＜Link＞ gate is
/// `link_condition_ok`).
fn appmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt23_093::TRAIT_EXACT_APPMON.matches(&d)
}

/// `(hand index, card)` for each [Appmon] Digimon card in hand whose ＜Link＞ box accepts `host`
/// (Q5367: "without paying the cost" waives the link COST only, never the [Link Condition]).
fn linkable_hand_slots(ctx: &Ctx, host: Iid) -> Vec<(usize, CardId)> {
    let p = ctx.controller;

    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(appmon_digimon) && ctx.link_condition_ok(c, p, &host)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[Main]`: ＜Draw 1＞, then place this Option in battle.
fn main_draw_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// `[All Turns]` triggered ＜Delay＞: one of your [Appmon] Digimon suspends → trash this Option,
/// then link 1 [Appmon] Digimon card from your hand to that Digimon for free.
const DELAY_LINK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        let hosts: Vec<Iid> = members
            .iter()
            .filter(|m| {
                m.owner == ctx.controller
                    && m.facts.is_digimon
                    && m.facts.matches_trait(&query::TRAIT_EXACT_APPMON)
            })
            .map(|m| m.iid.clone())
            .collect();
        if hosts.is_empty() {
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
        // §15-7-5: the link candidates are read in the continuation; the §16-17 trash cost is always
        // payable, so the gate is offered whenever the same-turn lock is clear.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Suspended { members } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let hosts: Vec<Iid> = members
                .iter()
                .filter(|m| {
                    m.owner == ctx.controller
                        && m.facts.is_digimon
                        && m.facts.matches_trait(&query::TRAIT_EXACT_APPMON)
                })
                .map(|m| m.iid.clone())
                .collect();

            let hosts: Vec<Iid> = hosts
                .into_iter()
                .filter(|host| !linkable_hand_slots(ctx, host.clone()).is_empty())
                .collect();
            let selected = match hosts.as_slice() {
                [only] => Some(only.clone()),
                _ => ctx
                    .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
                    .first()
                    .cloned(),
            };
            let Some(host) = selected else {
                return Ok(Outcome::Nothing);
            };
            let cands = linkable_hand_slots(ctx, host.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(hand_idx, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &LINK_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
                host,
                source: LinkCardSource::Hand(hand_idx),
                payment: Payment::WithoutPaying, // 「コストを支払わずに」
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-093",
    name: "ドッカンパンチ！",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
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
                "[Main] ＜Draw 1＞. Then, place this card in the battle area.",
                "【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】《1抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽1张卡》。此后，将此卡牌置于战斗区。",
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
                "[All Turns] When any of your [Appmon] trait Digimon suspend, ＜Delay＞.・You may link 1 [Appmon] trait Digimon card from your hand to 1 of those Digimon without paying the cost.",
                "【お互いのターン】特徴に「アプモン」を持つ自分のデジモンがレストしたとき、≪ディレイ≫。・自分の手札から、特徴に「アプモン」を持つデジモンカード1枚をそのデジモン1体にコストを支払わずにリンクできる。",
                "【雙方回合】我方擁有「APP獸」特徵的數碼寶貝休息時，《延遲》。・從我方手牌中，1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值即可與其中1隻數碼寶貝連線。",
                "【双方的回合】当我方拥有“应用兽”特征的数码宝贝转换为休息状态时，《延迟》。\n·可以从我方的手牌中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与其中1只数码宝贝链接。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_place(ctx),
        }),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_LINK_STAGES,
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

    // The field [Appmon] host (Lv.4 — satisfies the link card's "Lv.3 or higher").
    static APP_HOST: CardDef = CardDef {
        number: "T-AH",
        name: "AppHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // An [Appmon] Digimon card WITH a ＜Link＞ box (Lv.3+, cost 2).
    static APP_LINK: CardDef = CardDef {
        number: "T-AL",
        name: "AppLinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: Some(3),
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 2000,
        ..CardDef::EMPTY
    };
    // An [Appmon] Digimon card with NO ＜Link＞ box (Q5367 — never offered).
    static APP_NOLINK: CardDef = CardDef {
        number: "T-ANL",
        name: "AppNoLinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A helper whose [Main] suspends the host at iid 2 (drives Event::Suspended by effect).
    static SUSP: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(2),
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
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: draw 1, then place the Option in battle (the [Appmon] waiver covers the colour).
    #[test]
    fn main_draws_and_places() {
        let reg = Registry::new(vec![&CARD, &APP_HOST, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-AH"])); // [Appmon] on field → the waiver
        g.players[0].hand = vec!["BT23-093".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "used the Option, drew 1");
        assert_eq!(c.players[0].deck.len(), 2, "one card drawn");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-093")),
            "the Option placed in battle"
        );
    }

    // [All Turns] ＜Delay＞: your [Appmon] Digimon suspends (a turn after placement) → trash the
    // Option and link the hand [Appmon] card to THAT Digimon for free (memory untouched).
    #[test]
    fn delay_links_on_appmon_suspend() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &APP_HOST, &APP_LINK, &SUSP]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &["BT23-093"]).with_effect_placement()); // placed a previous turn (lock clear)
            g.players[0].battle.push(inst(2, &["T-AH"])); // the [Appmon] host
            g.players[0].battle.push(inst(7, &["T-SUSP"])); // the suspender
            g.players[0].hand = vec!["T-AL".into()];
            let mut e = Engine::new(g, &reg);
            let mut saw_benefit = false;
            let mut r = e.act(Action::ActivateMain { iid: 7 });
            let mut saw_gate = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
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
                    DecisionKind::ChooseCards { min, max, .. } => {
                        assert_eq!(
                            e.decision().unwrap().prompt.label.as_ref(),
                            Some(LINK_PICK.text())
                        );
                        assert_eq!((min, max), (0, 1));
                        saw_benefit = true;
                        assert!(e.game().players[0].trash.iter().any(|x| x == "BT23-093"));
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .find(|i| i.iid == 2)
                                .unwrap()
                                .suspended
                        );
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert!(
                saw_gate,
                "the ＜Delay＞ gate was offered on the [Appmon] suspend"
            );
            assert_eq!(r, StepResult::Idle);
            assert!(
                saw_benefit,
                "the optional benefit was offered after payment"
            );
            let c = e.committed();
            assert!(c.players[0].trash.iter().any(|x| x == "BT23-093"));
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .suspended
            );
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. }))
            );
            if accept {
                assert!(
                    !c.players[0].battle.iter().any(|i| i.iid == 1),
                    "the ＜Delay＞ trashed the Option"
                );
                assert!(c.players[0].trash.iter().any(|x| x == "BT23-093"));
                let host = c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("the host");
                assert!(
                    host.links().iter().any(|l| l == "T-AL"),
                    "the [Appmon] card linked to THAT Digimon"
                );
                assert!(c.players[0].hand.is_empty(), "the link card left the hand");
                assert_eq!(c.memory, 5, "linked without paying the cost");
            } else {
                assert_eq!(c.players[0].hand, vec!["T-AL".to_string()]);
                assert!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .links()
                        .is_empty()
                );
                assert_eq!(c.memory, 5);
            }
        }
    }

    // [Security]: place this Option in the battle area.
    #[test]
    fn security_places_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT23-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-093")),
            "the Option was placed in the battle area"
        );
    }

    // Q5367 + §15-7-4/-5: an [Appmon] card WITHOUT a ＜Link＞ box is not a candidate, yet the gate
    // is still offered; answering yes really trashes the Option and the link is simply skipped.
    #[test]
    fn the_delay_gate_is_offered_with_no_linkable_card() {
        let reg = Registry::new(vec![&CARD, &APP_HOST, &APP_NOLINK, &SUSP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-093"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-AH"]));
        g.players[0].battle.push(inst(7, &["T-SUSP"]));
        g.players[0].hand = vec!["T-ANL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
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
        assert!(saw_gate, "the gate was offered with no linkable card");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option was trashed"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT23-093"));
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ANL"),
            "the card without a ＜Link＞ box stayed in hand (Q5367)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }
}
