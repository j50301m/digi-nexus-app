//! BT22-088 Arisa Kinosaki（城之崎有紗） — Tamer / Yellow / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1
//!     [Arisa Kinosaki] from your hand without paying the cost. Then, if you don't have a Digimon, you
//!     may play 1 [Shoemon] from your trash without paying the cost.
//!   [All Turns] When any of your Tokens or [Puppet] trait Digimon are played, by suspending this Tamer,
//!     ＜Draw 1＞.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q4958, Q5559.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_088::RETURN_GATE;

use crate::decision::prompt::catalog::bt22_088::ARISA_PICK;

use crate::decision::prompt::catalog::bt22_088::DRAW_GATE;
use crate::decision::prompt::catalog::bt22_088::SHOEMON_PICK;

/// Every index in `cards` holding a card named `name` (alias-aware exact name). §15-10 「1枚」 is
/// the controller's choice, so all same-named copies are offered — several printings share these
/// names and their boxes differ.
fn zone_named(cards: CardNumbers<'_>, ctx: &Ctx, name: &crate::NameRef) -> Vec<usize> {
    cards
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| name.matches(&d)))
        .map(|(i, _)| i)
        .collect()
}

/// A Token OR [Puppet]-trait Digimon (the `[All Turns]` draw trigger predicate).
fn token_or_puppet(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.is_token() || crate::card_query::catalog::bt22_088::TRAIT_EXACT_1.matches(&d))
}

/// `[Start of Your Main Phase]`: return this Tamer to play [Arisa] from hand, then (if no Digimon)
/// [Shoemon] from trash — the return cost gates both plays (Q4958).
const START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-5: returning this Tamer is always payable, and whether either play is possible is the
        // benefit's business — both are read in the continuation (Q4958: both still need the cost).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            // "you may play 1 [Arisa Kinosaki] from your hand without paying the cost".
            let arisa = zone_named(
                ctx.game.own_hand(),
                ctx,
                &crate::card_query::catalog::bt22_088::NAME_EXACT_1,
            );
            if !arisa.is_empty()
                && let Some(&pos) = ctx
                    .for_play(
                        p,
                        CardZone::Hand,
                        ctx.pick_from_cards_prompt(
                            arisa
                                .iter()
                                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                                .collect(),
                            0,
                            1,
                            &ARISA_PICK,
                        ),
                    )?
                    .first()
                && let Some(&index) = arisa.get(pos)
            {
                ops.push(Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: p,
                    zone: Zone::Hand,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                });
            }
            if ops.is_empty() {
                play_shoemon(ctx)
            } else {
                Ok(Outcome::then_sequence(ops, |ctx, _| play_shoemon(ctx)))
            }
        }),
    }),
};

fn play_shoemon(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // "Then, if you don't have a Digimon, you may play 1 [Shoemon] from your trash …"
    let can_shoemon = ctx.all_digimons(Filter::your_digimon()).is_empty();
    let shoemon = zone_named(
        ctx.game.trash(p),
        ctx,
        &crate::card_query::catalog::bt22_088::NAME_EXACT_2,
    );
    if can_shoemon
        && !shoemon.is_empty()
        && let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(
                    shoemon
                        .iter()
                        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                        .collect(),
                    0,
                    1,
                    &SHOEMON_PICK,
                ),
            )?
            .first()
        && let Some(&index) = shoemon.get(pos)
    {
        ops.push(Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        });
    }
    Ok(ops_or_nothing(ops))
}

/// `[All Turns]` `When::WhenPlayed` broadcast: when your Token / [Puppet] Digimon is played, by
/// suspending this Tamer, ＜Draw 1＞.
fn on_token_or_puppet_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "any of YOUR Tokens or [Puppet] trait Digimon".
        if player != ctx.controller
            || !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| token_or_puppet(&d))
        {
            return false;
        }
        true
    })
}

const ON_TOKEN_OR_PUPPET_PLAYED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: the "by suspending" cost needs an unsuspended, un-locked Tamer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DRAW_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-088",
    name: "城之崎有紗",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1 [Arisa Kinosaki] from your hand without paying the cost. Then, if you don't have a Digimon, you may play 1 [Shoemon] from your trash without paying the cost.",
                "【自分のメインフェイズ開始時】このテイマーをデッキの下に戻すことで、自分の手札から、「城之崎有紗」1枚をコストを支払わずに登場できる。その後、自分のデジモンがいないなら、自分のトラッシュから、「シューモン」1枚をコストを支払わずに登場できる。",
                "【我方主要階段開始時】將此馴獸師放回卡組下面，從我方手牌中，1張「城之崎有紗」不需耗費消耗值即可登場。之後，若場上不存在我方的數碼寶貝，從我方廢卡區中，1張「鞋子獸」不需耗費消耗值即可登場。",
                "【我方的主要阶段开始时】可将此驯兽师放回到卡组的最下方，并可以从我方的手牌中，不支付费用登场1张“城之崎有纱”。此后，若我方的场上不存在数码宝贝，则可以从我方的废弃区中，不支付费用登场1张“鞋鞋兽”。",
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
                "[All Turns] When any of your Tokens or [Puppet] trait Digimon are played, by suspending this Tamer, ＜Draw 1＞.",
                "【お互いのターン】自分のトークンか特徴に「パペット型」を持つ自分のデジモンが登場したとき、このテイマーをレストさせることで、≪1ドロー≫。",
                "【雙方回合】我方的指示物或我方擁有「玩偶型」特徵的數碼寶貝登場時，使此馴獸師休息，並《1抽》。",
                "【双方的回合】当我方的替代卡或我方拥有“玩偶型”特征的数码宝贝登场时，可将此驯兽师转换为休息状态，并《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    on_token_or_puppet_played_trigger,
                )),
                stages: &ON_TOKEN_OR_PUPPET_PLAYED_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOEMON: CardDef = CardDef {
        number: "T-SHOE",
        name: "シューモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static PUPPET: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: return self, play another Arisa from hand; with no Digimon, also play
    // Shoemon from trash.
    #[test]
    fn start_of_main_recurs_self_and_plays() {
        let reg = Registry::new(vec![&CARD, &SHOEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing into Main fires [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-088"], false));
        g.players[0].hand = vec!["BT22-088".into()]; // another Arisa in hand
        g.players[0].trash = vec!["T-SHOE".into()]; // a Shoemon in trash
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
            c.players[0].deck.first().map(|card| card.as_str()) == Some("BT22-088"),
            "the original Arisa returned to the deck bottom"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-088")),
            "a new Arisa was played from hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SHOE")),
            "Shoemon was played from trash (you had no Digimon)"
        );
    }

    // §15-10 「「シューモン」1枚」 — WHICH [Shoemon] is the controller's choice. Six printings share
    // the name and their boxes differ, so taking the first index in the trash decides for the
    // player which [On Play] they get back.
    #[test]
    fn every_same_named_copy_in_the_trash_is_offered() {
        static SHOEMON2: CardDef = CardDef {
            number: "T-SHOE2",
            name: "シューモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::PUPPET],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SHOEMON, &SHOEMON2, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-088"], false));
        g.players[0].trash = vec!["T-SHOE".into(), "T-SHOE2".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut offered: Vec<CardId> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered = options.clone();
                    // The SECOND copy — unreachable while the card scans by position.
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            offered,
            vec!["T-SHOE".to_string(), "T-SHOE2".to_string()],
            "both same-named copies are candidates"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SHOE2")),
            "the copy the player chose is the one that came back"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SHOE"),
            "the copy they did not choose stays in the trash"
        );
    }

    // §15-7-5: with neither an [Arisa Kinosaki] in hand nor a [Shoemon] in the trash, the return is
    // still offered — putting this Tamer on the bottom of the deck is worth doing on its own.
    #[test]
    fn the_return_gate_is_offered_with_neither_card_to_play() {
        let reg = Registry::new(vec![&CARD, &SHOEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-088"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
                    == Some(&RETURN_GATE)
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
                        == Some(&RETURN_GATE)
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
        assert!(saw_gate, "the gate was offered with nothing to play");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "the cost was really paid — the Tamer left the field"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT22-088"),
            "it went to the bottom of the deck"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [All Turns]: playing a [Puppet] Digimon → suspend Arisa, ＜Draw 1＞.
    #[test]
    fn puppet_played_suspends_and_draws() {
        let reg = Registry::new(vec![&CARD, &PUPPET, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-088"], false)); // Arisa unsuspended
        g.players[0].hand = vec!["T-PUP".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let hand_before = 0; // after playing Puppet the hand is empty, then ＜Draw 1＞ → 1
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Arisa suspended as the cost"
        );
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "＜Draw 1＞");
    }

    // [Security] (effect index 2): a checked Arisa is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-FILL"], false)); // attacker
        g.players[0].security = vec!["BT22-088".into()];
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
                .any(|i| i.stack() == vec!["BT22-088".to_string()]),
            "Arisa entered the field as a Tamer from security"
        );
    }
    #[test]
    fn first_play_finishes_before_second_gate_and_declining_it_keeps_the_tail() {
        let reg = Registry::new(vec![&CARD, &SHOEMON]);
        for accept_first in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Breeding;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT22-088"], false));
            g.players[0].hand = vec!["BT22-088".into()];
            g.players[0].trash = vec!["T-SHOE".into()];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::AdvancePhase);
            let mut saw_second = false;
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                if e.decision()
                    .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                    && (d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DRAW_GATE))
                {
                    result = e.resume(Answer::Optional(None));
                    continue;
                }
                result = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&RETURN_GATE) =>
                    {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { min: 0, .. }
                        if d.prompt.label.as_ref() == Some(&ARISA_PICK) =>
                    {
                        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                        e.answer_choice(Answer::Indices(if accept_first {
                            vec![0]
                        } else {
                            vec![]
                        }))
                    }
                    DecisionKind::ChooseCards { min: 0, .. }
                        if d.prompt.label.as_ref() == Some(&SHOEMON_PICK) =>
                    {
                        saw_second = true;
                        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                        assert_eq!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .any(|i| i.iid == 40 && i.stack() == vec!["BT22-088".to_string()]),
                            accept_first
                        );
                        assert_eq!(e.game().players[0].hand.len(), usize::from(!accept_first));
                        assert_eq!(e.game().players[0].trash, vec!["T-SHOE".to_string()]);
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::YesNo | DecisionKind::Confirm
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&DRAW_GATE) =>
                    {
                        e.answer_choice(Answer::Bool(false))
                    }
                    other => panic!("unexpected {other:?}"),
                };
            }
            assert!(saw_second);
            assert_eq!(result, StepResult::Idle);
            assert!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack() == vec!["T-SHOE".to_string()])
            );
            assert_eq!(
                e.committed().players[0]
                    .deck
                    .first()
                    .map(|card| card.as_str()),
                Some("BT22-088")
            );
            assert_eq!(e.committed().memory, 5);
        }
    }
}
