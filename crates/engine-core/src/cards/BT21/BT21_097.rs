//! BT21-097 App Link（アプリンク） — Option / Green / play cost 3 / [Appmon].
//! [Effect]
//!   While you have a Digimon or Tamer with the [Appmon] trait on the field, you can ignore this
//!     card's color requirements.
//!   [Main] Reveal the top 3 cards of your deck. Add 1 card with the [Appmon] or [App Driver] trait
//!     among them to the hand. Trash the rest. Then, place this card in the battle area.
//!   [End of Your Turn] ＜Delay＞
//!     ・You may link 1 card from your hand with 1 of your Digimon without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Place this card in the battle area.
//! Q&A: Q4621, Q4734.

use crate::card_query::catalog::bt21_097 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_097::DELAY_CARD;
use crate::decision::prompt::catalog::bt21_097::DELAY_GATE;
use crate::decision::prompt::catalog::bt21_097::DELAY_HOST;

/// "a card with the [Appmon] or [App Driver] trait" — the [Main] reveal target (any card type).
fn appmon_or_app_driver(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::TRAIT_EXACT_APPMON) || c.matches_trait(&query::TRAIT_EXACT_2)
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt21_097::TRAIT_EXACT_APPMON.matches(card)
}

/// The hand cards (with their hand index) that can link onto at least one of your Digimon
/// (Q4621: the card must have a ＜Link＞ ability).
fn linkable_hand_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    let hosts = ctx.all_digimons(Filter::your_digimon());

    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            hosts
                .iter()
                .any(|h| ctx.link_condition_ok(c, ctx.controller, h))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// The Digimon of yours whose ＜Link＞ condition accepts `card`.
fn link_hosts_for(ctx: &Ctx, card: &CardId) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| ctx.link_condition_ok(card, ctx.controller, h))
        .collect()
}

/// effect[0] `[Main]`: reveal top 3, add 1 [Appmon]/[App Driver] card, trash rest, then place in battle.
fn main_reveal_place(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest_then(ctx, 3, appmon_or_app_driver, |_| {
        Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]))
    })
}

/// effect[1] `[End of Your Turn]` ＜Delay＞: by trashing this Option, link 1 ＜Link＞-having hand card to
/// 1 of your Digimon for free.
const DELAY_LINK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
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
        // §16-17's trash cost is always payable; §15-7-5 leaves the linkable-hand pool (Q4621: the card
        // must have a ＜Link＞) to the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: the hand card and its host are chosen on the board the cost left behind.
            let hand_cands = linkable_hand_slots(ctx);
            if hand_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = hand_cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &DELAY_CARD)?.first() else {
                return Ok(Outcome::Nothing);
            };
            let Some((hand_idx, card)) = hand_cands.get(pos).cloned() else {
                return Ok(Outcome::Nothing);
            };
            let Some(host) = ctx
                .pick_from_iids_prompt(link_hosts_for(ctx, &card), 1, 1, &DELAY_HOST)?
                .first()
                .cloned()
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
    number: "BT21-097",
    name: "アプリンク",
    card_type: CardType::Option,
    colors: &[Color::Green],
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
                "[Main] Reveal the top 3 cards of your deck. Add 1 card with the [Appmon] or [App Driver] trait among them to the hand. Trash the rest. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の特徴に「アプモン」/「アプリドライヴァー」を持つカード1枚を手札に加える。残りは破棄する。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張擁有「APP獸」/「APP驅動者」特徵的卡片加入手牌。廢除其餘卡片。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张拥有“应用兽”/“应用驱动持有者”特征的卡牌加入手牌。剩余的卡牌丢弃。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] ＜Delay＞ ・You may link 1 card from your hand with 1 of your Digimon without paying the cost.",
                "【自分のターン終了時】≪ディレイ≫・自分の手札から、カード1枚を自分のデジモン1体にコストを支払わずにリンクできる。",
                "【我方回合結束時】《延遲》・從我方手牌中，1張卡片不需耗費消耗值即可與我方1隻數碼寶貝連線。",
                "【我方的回合结束时】《延迟》\n·可以从我方的手牌中，不支付费用将1张卡牌与我方的1只数码宝贝链接。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_reveal_place(ctx),
        }),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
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

    static APPMON: CardDef = CardDef {
        number: "T-APP",
        name: "ガッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "App Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APP_DRIVER],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Appmon] link card (host trait [Appmon]) — a valid ＜Delay＞ link candidate.
    static LINKCARD: CardDef = CardDef {
        number: "T-LNK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: reveal 3 → add the [App Driver] card, trash the rest, place the Option in battle.
    #[test]
    fn main_adds_appmon_trait_card_then_places() {
        let reg = Registry::new(vec![&CARD, &APPMON, &DRIVER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-APP"])); // green field card (§4-22) + [Appmon] waiver
        g.players[0].hand = vec!["BT21-097".into()];
        // revealed top 3 = DRIVER(o0), FILLER(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-DRV".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DRV".to_string()),
            "[App Driver] card added"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the rest trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-097")),
            "the Option was placed in the battle area"
        );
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
        g.players[0].security = vec!["BT21-097".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-097")),
            "the Option was placed in the battle area"
        );
    }

    // §15-7-5: with no ＜Link＞-having hand card, the ＜Delay＞ gate is still offered and saying yes
    // really trashes the Option (the §16-17 cost).
    #[test]
    fn the_delay_gate_is_offered_with_no_linkable_hand_card() {
        let reg = Registry::new(vec![&CARD, &APPMON, &LINKCARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-097"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-APP"]));
        g.players[0].hand = vec!["T-FILL".into()]; // no ＜Link＞ ability → nothing linkable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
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
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ cost was really paid (the Option was trashed)"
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
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [End of Your Turn] ＜Delay＞: at end of your turn, trash this Option + link a ＜Link＞ hand card
    // onto one of your [Appmon] Digimon for free.
    #[test]
    fn delay_links_hand_card_free_at_end_of_turn() {
        let reg = Registry::new(vec![&CARD, &APPMON, &LINKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-097"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-APP"])); // an [Appmon] host
        g.players[0].hand = vec!["T-LNK".into()];
        let mut e = Engine::new(g, &reg);
        // End the turn (Action::Pass) → the [End of Your Turn] ＜Delay＞ fires.
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate was offered at end of turn");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.links().iter().any(|l| l == "T-LNK")),
            "the hand card linked onto the [Appmon] Digimon for free"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &APPMON, &LINKCARD]);
            let mut g = crate::cards::common::choice_obligation_game(3, 50);
            g.players[0]
                .battle
                .push(inst(1, &["BT21-097"]).with_effect_placement());
            g.players[0].battle.push(inst(2, &["T-APP"]));
            g.players[0].hand = vec!["T-LNK".into()];
            g.players[1].deck = vec!["T-APP".into(); 3];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, DELAY_CARD.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].trash.iter().any(|v| v == "BT21-097"));
            assert!(c.players[seat].hand.iter().any(|v| v == "T-LNK"));
            assert!(c.players[seat].battle.iter().all(|i| i.links().is_empty()));
        }
    }
}
