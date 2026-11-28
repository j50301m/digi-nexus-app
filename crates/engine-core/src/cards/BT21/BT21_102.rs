//! BT21-102 Tai Kamiya（八神太一） — Tamer / White / play cost 4 / [ADVENTURE]·[Hero].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Your Turn] When one of your Digimon attacks, by suspending this Tamer, ＜Draw 1＞.
//!   [Main] [Once Per Turn] You may play 1 [ADVENTURE] or [Hero] trait card with a play cost of 2 or
//!     less from your hand without paying the cost. For each of your Tamers' colors, add 1 to this
//!     effect's play cost maximum. Then, return this Tamer to the bottom of the deck.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! (no official Q&A)
//!
//! References: §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_102::ATTACK_GATE;
use crate::decision::prompt::catalog::bt21_102::PLAY_PICK;

/// "an [ADVENTURE] or [Hero] trait card" — the [Main] play target (any card type).
fn adventure_or_hero(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt21_102::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt21_102::TRAIT_EXACT_2.matches(&d)
}

/// effect[0] `[Start of Your Turn]`: memory ≤ 2 → set to 3.
fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// effect[1] `[Your Turn]` (`When::WhenYouAttack`): when one of your Digimon attacks, by suspending
/// this Tamer, ＜Draw 1＞.
const ON_ATTACK_DRAW_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Attacking { .. } = &ctx.event else {
            return false;
        };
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
        offer: CostOffer::Optional(&ATTACK_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

/// effect[2] `[Main][Once Per Turn]`: optionally play 1 [ADVENTURE]/[Hero] hand card within the
/// tamer-colour-boosted cost maximum for free, then return this Tamer to the deck bottom.
fn main_play_bounce(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "play cost of 2 or less" + "for each of your Tamers' colours, add 1" (distinct across all Tamers).
    let cap = 2 + tamer_total_colors(ctx.game, ctx.registry, p, |_| true) as i32;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| adventure_or_hero(d) && d.is_play_cost_at_most(cap))
        })
        .map(|(i, _)| i)
        .collect();
    let mut ops = Vec::new();
    // "You may play …" — a labeled gate then a mandatory pick (skipped with no candidate).
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        if let Some(index) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j).copied())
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
    }
    // "Then, return this Tamer to the bottom of the deck." — unconditional once activated.
    ops.push(Op::ReturnToDeckBottom {
        iid: me,
        top: false,
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-102",
    name: "八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::ADVENTURE, crate::TypeTrait::HERO],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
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
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] You may play 1 [ADVENTURE] or [Hero] trait card with a play cost of 2 or less from your hand without paying the cost. For each of your Tamers' colors, add 1 to this effect's play cost maximum. Then, return this Tamer to the bottom of the deck.",
                "【メイン】[ターンに1回]自分の手札から、特徴に「アドベンチャー」/「ヒーロー」を持つ登場コスト2以下のカード1枚をコストを支払わずに登場できる。自分のテイマーの色1色ごとに、この効果の登場コスト上限+1。その後、このテイマーをデッキの下に戻す。",
                "【主要】［每回合1次］從我方手牌中，1張擁有「大冒險」/「英雄」特徵登場消耗值2以下的卡片不需耗費消耗值即可登場。我方馴獸師每有1種顏色，此效果的登場消耗值上限+1。之後，將此馴獸師放回卡組下面。",
                "【主要】[每回合1次]可以从我方的手牌中，不支付费用登场1张拥有“大冒险”/“HERO”特征且登场费用不高于2的卡牌。我方的驯兽师每有1种颜色，此效果的登场费用上限+1。此后，将此驯兽师放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon attacks, by suspending this Tamer, ＜Draw 1＞.",
                "【自分のターン】自分のデジモンがアタックしたとき、このテイマーをレストさせることで、≪1ドロー≫。",
                "【我方回合】我方數碼寶貝攻擊時，使此馴獸師休息，《1抽》。",
                "【我方的回合】当我方的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并《抽1张卡》。",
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
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_ATTACK_DRAW_STAGES,
            },
        ),
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| main_play_bounce(ctx),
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

    static HERO2: CardDef = CardDef {
        number: "T-H2",
        name: "Heromon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::HERO],
        ..CardDef::EMPTY
    };
    static HERO4: CardDef = CardDef {
        number: "T-H4",
        name: "Bigheromon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::HERO],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: memory 2 ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-102"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Your Turn]: when your Digimon attacks, suspend Tai → ＜Draw 1＞.
    #[test]
    fn on_attack_suspends_tai_and_draws() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-102"])); // Tai
        g.players[0].battle.push(inst(2, &["T-ATK"])); // the attacker
        g.players[1].security = vec!["T-PLN".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let hand_before = g.players[0].hand.len();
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Tai suspended (the cost)"
        );
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "＜Draw 1＞");
    }

    // [Main][OPT]: play a [Hero] Lv.3 (cost 2 ≤ cap 3 with Tai's white) for free, then return Tai to
    // the deck bottom. The cost-4 [Hero] is NOT offered (over the cap).
    #[test]
    fn main_plays_within_cost_cap_then_bounces_self() {
        let reg = Registry::new(vec![&CARD, &HERO2, &HERO4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-102"])); // Tai (white → cap 2 + 1 = 3)
        g.players[0].hand = vec!["T-H2".into(), "T-H4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-H2".to_string()],
                        "only the ≤cap [Hero] is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 5, "the play was free");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-H2")),
            "the [Hero] Lv.3 entered for free"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Tai returned to the deck (left the field)"
        );
        assert!(
            c.players[0].deck.first().is_some_and(|x| x == "BT21-102"),
            "Tai on the deck bottom"
        );
    }

    // Regression (through `common::tamer_total_colors`): "for each of your Tamers'
    // colors" counts the Tamers' CURRENT colours. Tai is printed white; an effect gave him green
    // (§2-2 gained colour, Q1728) ⇒ 2 colours ⇒ cap 2 + 2 = 4 ⇒ the cost-4 [Hero] is offered and
    // enters for free. (The printed read counted 1 ⇒ cap 3 ⇒ the cost-4 [Hero] was never offered.)
    #[test]
    fn main_cost_cap_counts_a_tamer_colour_gained_by_effect() {
        let reg = Registry::new(vec![&CARD, &HERO2, &HERO4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        let mut tai = inst(1, &["BT21-102"]); // printed WHITE
        tai.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tai);
        g.players[0].hand = vec!["T-H2".into(), "T-H4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-H2".to_string(), "T-H4".to_string()],
                        "white + the gained green ⇒ cap 4 ⇒ BOTH [Hero] cards are offered"
                    );
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5, "the play was free");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-H4")),
            "the cost-4 [Hero] entered for free under the colour-raised cap"
        );
    }

    // [Security]: a checked Tai is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-PLN"]));
        g.players[0].security = vec!["BT21-102".into()];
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT21-102".to_string()]),
            "Tai entered the field from security for free"
        );
    }
}
