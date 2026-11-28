//! BT22-097 Music of the Heart（心の音楽） — Option / Yellow / play cost 2 / [Appmon].
//! [Effect]
//!   While you have an [Appmon] trait Digimon or Tamer on the field, you can ignore this card's color
//!     requirements.
//!   [Main] ＜Draw 1＞. Then, place this card in the battle area.
//!   [All Turns] When any of your [Appmon] trait Digimon are played, ＜Delay＞.
//!     ・You may link 1 [Appmon] trait Digimon card from your hand to 1 of your Digimon without paying
//!       the cost.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Place this card in the battle area.
//! Q&A: Q4967, Q4968.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_097::DELAY_CARD;
use crate::decision::prompt::catalog::bt22_097::DELAY_GATE;
use crate::decision::prompt::catalog::bt22_097::DELAY_HOST;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt22_097::TRAIT_EXACT_1.matches(card)
}

/// An [Appmon]-trait Digimon (the play trigger predicate + the link-card predicate).
fn appmon_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && matches_appmon_digimon(d)
}

fn field_appmon_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && matches_appmon_digimon(d)
}

fn matches_appmon_digimon(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt22_097::TRAIT_EXACT_1.matches(&d)
}

/// effect[0] `[Main]`: ＜Draw 1＞, then place this Option in battle.
fn main_draw_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// `(hand index, card)` for every [Appmon] Digimon card in hand that can link onto one of the
/// controller's Digimon (Q4968: it must carry a ＜Link＞).
fn linkable_hand_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    let p = ctx.controller;
    let hosts = ctx.all_digimons(Filter::your_digimon());
    if hosts.is_empty() {
        return Vec::new();
    }

    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| appmon_digimon(&d))
                && hosts.iter().any(|h| ctx.link_condition_ok(c, p, h))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// effect[1] `[All Turns]` triggered ＜Delay＞: when your [Appmon] Digimon is played, trash this Option
/// then link 1 [Appmon] Digimon card (with ＜Link＞) from hand to 1 of your Digimon for free.
fn delay_link_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "any of YOUR [Appmon] trait Digimon".
        if player != ctx.controller
            || !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| field_appmon_digimon(&d))
        {
            return false;
        }
        true
    })
}

const DELAY_LINK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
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

        // §16-17's trash cost is always payable; §15-7-5 leaves the linkable-hand pool (Q4968: the card
        // must carry a ＜Link＞) to the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hosts and hand cards are read, and chosen, on the board this
            // Option's own trash left behind.
            let cands = linkable_hand_slots(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((hand_idx, card)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DELAY_CARD)?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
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
                source: LinkCardSource::Hand(hand_idx),
                payment: Payment::WithoutPaying, // 「コストを支払わずに」
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-097",
    name: "心の音楽",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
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
                "[All Turns] When any of your [Appmon] trait Digimon are played, ＜Delay＞.・You may link 1 [Appmon] trait Digimon card from your hand to 1 of your Digimon without paying the cost.",
                "【お互いのターン】特徴に「アプモン」を持つ自分のデジモンが登場したとき、≪ディレイ≫。 ・自分の手札から、特徴に「アプモン」を持つデジモンカード1枚を自分のデジモン1体にコストを支払わずにリンクできる。",
                "【雙方回合】我方擁有「APP獸」特徵的數碼寶貝登場時，《延遲》。 ・從我方手牌中，1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值即可與我方1隻數碼寶貝連線。",
                "【双方的回合】当我方拥有“应用兽”特征的数码宝贝登场时，《延迟》。\n·可以从我方的手牌中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与我方1只数码宝贝链接。",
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
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(delay_link_trigger)),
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
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // An [Appmon] link card (host trait [Appmon]) — a valid ＜Delay＞ link candidate.
    static LINKCARD: CardDef = CardDef {
        number: "T-LNK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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

    // Colour waiver: an [Appmon] Digimon in the battle area lets the yellow Option ignore its colour req.
    #[test]
    fn waiver_lives_with_appmon_on_field() {
        let reg = Registry::new(vec![&CARD, &APPMON]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["T-APP"]));
        g.phase = Phase::Main;
        g.memory = 10;
        g.players[0].hand.push(CARD.number.into());
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    // [Main]: ＜Draw 1＞, then place the Option in battle.
    #[test]
    fn main_draws_and_places() {
        let reg = Registry::new(vec![&CARD, &APPMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-APP"])); // [Appmon] on the field → waiver
        g.players[0].hand = vec!["BT22-097".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "＜Draw 1＞");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-097")),
            "the Option placed in battle"
        );
    }

    // [All Turns] triggered ＜Delay＞: playing an [Appmon] Digimon → trash the Option + link a hand
    // ＜Link＞ card onto one of your Digimon for free.
    #[test]
    fn delay_links_on_appmon_played() {
        let reg = Registry::new(vec![&CARD, &APPMON, &LINKCARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-097"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-APP"])); // an [Appmon] host for the link
        g.players[0].hand = vec!["T-APP".into(), "T-LNK".into()]; // play the Appmon (idx 0), link T-LNK
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered on the [Appmon] play"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.links().iter().any(|l| l == "T-LNK")),
            "the [Appmon] link card linked for free"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
    }

    // §15-7-5: with no linkable [Appmon] card in hand the link cannot happen, but §16-17's trash
    // cost is still offered and still paid — clearing the Option off the board is worth doing.
    #[test]
    fn the_delay_gate_is_offered_with_no_linkable_hand_card() {
        let reg = Registry::new(vec![&CARD, &APPMON, &LINKCARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-097"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-APP"]));
        // Only the [Appmon] being played is in hand — nothing left that carries a ＜Link＞.
        g.players[0].hand = vec!["T-APP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered with nothing to link"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option was trashed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security] (effect index 2): a checked Option is placed in the battle area.
    #[test]
    fn security_places_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-FILL"])); // attacker
        g.players[0].security = vec!["BT22-097".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-097".to_string()]),
            "the Option entered the battle area from security"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &APPMON, &LINKCARD, &FILLER]);
            let mut g = crate::cards::common::choice_obligation_game(5, 50);
            g.players[0]
                .battle
                .push(inst(1, &["BT22-097"]).with_effect_placement());
            g.players[0].battle.push(inst(2, &["T-APP"]));
            g.players[0].hand = vec!["T-APP".into(), "T-LNK".into()];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, DELAY_CARD.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].trash.iter().any(|v| v == "BT22-097"));
            assert!(c.players[seat].hand.iter().any(|v| v == "T-LNK"));
            assert!(c.players[seat].battle.iter().all(|i| i.links().is_empty()));
        }
    }
}
