//! BT20-086 Altea（アルテア） — Tamer / Black / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Start of Your Main Phase] By placing 1 play cost 4 or lower black Digimon card with the [Cyborg]
//!     or [Machine] trait from your hand or trash as any of your [Cyborg] or [Machine] trait Digimon's
//!     bottom digivolution card, flip your opponent's top face-down security card face up.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q4370, Q4422, Q4423, §15-7, §15-7-4, §8-1-2-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_086::CARD_PICK;
use crate::decision::prompt::catalog::bt20_086::HOST_PICK;
use crate::decision::prompt::catalog::bt20_086::PLACE_GATE;

/// "a play cost 4 or lower black Digimon card with the [Cyborg] or [Machine] trait" (the cost card).
fn cost_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Black)
        && d.is_play_cost_at_most(4)
        && (crate::card_query::catalog::bt20_086::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt20_086::TRAIT_EXACT_2.matches(&d))
}

/// A field [Cyborg]/[Machine] Digimon (the host the cost card is placed under).
fn cyborg_or_machine_host(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (crate::card_query::catalog::bt20_086::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt20_086::TRAIT_EXACT_2.matches(&d))
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

static START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
            accept: cost_card,
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&CARD_PICK),
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::your_digimon())
                        .into_iter()
                        .filter(|iid| {
                            top_card_def(ctx.game, ctx.registry, iid)
                                .is_some_and(|d| cyborg_or_machine_host(&d))
                        })
                        .collect()
                },
                prompt: &HOST_PICK,
                auto_single: false,
            },
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;
            {
                Ok(Outcome::Sequence(vec![
                    // N5 (Q4370/Q4423): flip the opponent's topmost face-down security card face up.
                    Op::FlipSecurityFaceUp { player: 1 - p },
                ]))
            }
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT20-086",
    name: "アルテア",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By placing 1 play cost 4 or lower black Digimon card with the [Cyborg] or [Machine] trait from your hand or trash as any of your [Cyborg] or [Machine] trait Digimon's bottom digivolution card, flip your opponent's top face-down security card face up.",
                "【自分のメインフェイズ開始時】自分の手札/トラッシュから、特徴に「サイボーグ型」/「マシーン型」を持つ黒の登場コスト4以下のデジモンカード1枚を特徴に「サイボーグ型」/「マシーン型」を持つ自分のデジモンの進化元の下に置くことで、相手の裏向きのセキュリティを上から1枚表向きにする。",
                "【我方主要階段開始時】從我方手牌/廢卡區中，將1張擁有「生化型」/「機械型」特徵黑色登場消耗值4以下的數碼寶貝卡放置在我方擁有「生化型」/「機械型」特徵的數碼寶貝的進化元下面，從對方背面朝上的安全區最上面將1張卡片翻成正面朝上。",
                "【我方的主要阶段开始时】可从我方的手牌/废弃区中，将1张拥有“改造型”/“机械型”特征且登场费用不高于4的黑色数码宝贝卡牌置于我方拥有“改造型”/“机械型”特征的数码宝贝进化源最下方，并将对方安防区最上方1张正面朝下的卡牌变为正面朝上。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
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

    // A black [Cyborg] Digimon ≤cost4 (the cost card).
    static COST_CARD: CardDef = CardDef {
        number: "T-COST",
        name: "Costmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A field [Machine] Digimon (the host).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-086"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "≤2 memory set to 3");
    }

    // [Start of Your Main Phase]: place a ≤cost4 black [Cyborg] card from hand under a [Machine] host →
    // flip the opponent's top face-down security face up.
    #[test]
    fn places_cost_card_and_flips_opponent_security() {
        let reg = Registry::new(vec![&CARD, &COST_CARD, &HOST, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-086"]));
        g.players[0].battle.push(inst(2, &["T-HOST"])); // the [Machine] host
        g.players[0].hand = vec!["T-COST".into()]; // the cost card
        g.players[1].security = vec![
            SecCard::down("T-PLAIN".into()),
            SecCard::down("T-PLAIN".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-COST"),
            "cost card at the bottom"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-COST"),
            "the cost card left the hand"
        );
        assert!(
            c.players[1].security.last().is_some_and(|s| s.faceup),
            "the opponent's top security card is now face up"
        );
    }

    // §15-7-4: the placement cost is the player's choice — declining places nothing and flips nothing.
    #[test]
    fn declining_the_place_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &COST_CARD, &HOST, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-086"]));
        g.players[0].battle.push(inst(2, &["T-HOST"]));
        g.players[0].hand = vec!["T-COST".into()];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&PLACE_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&PLACE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false)) // decline
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the placement cost was offered, not forced");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-COST"),
            "declined → the cost card stayed in hand"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1),
            "declined → nothing was placed under the host"
        );
        assert!(
            c.players[1].security.last().is_some_and(|s| !s.faceup),
            "declined → no flip"
        );
    }

    // REVERT-PROOF: with NO host (no [Cyborg]/[Machine] Digimon), the cost can't be paid → no flip.
    #[test]
    fn no_host_means_no_flip() {
        let reg = Registry::new(vec![&CARD, &COST_CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-086"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"])); // a non-[Cyborg]/[Machine] Digimon
        g.players[0].hand = vec!["T-COST".into()];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].security.last().is_some_and(|s| !s.faceup),
            "no host → no placement → no flip (security still face down)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-COST"),
            "the cost card stayed in hand"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"]));
        g.players[0].security = vec!["BT20-086".into()];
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-086")),
            "Altea played from security for free"
        );
    }
}
