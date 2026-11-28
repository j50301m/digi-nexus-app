//! BT25-023 Gaogamon（ガオガモン） — Digimon / Blue / Lv.4 / DP 6000 / play 5 / Champion / Data /
//!   [Beast]/[DATA SQUAD].
//! Digivolve: Blue Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DATA SQUAD] trait: Cost 2
//! [Effect]
//!   [On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1
//!     [Thomas H. Norstein] from your hand without paying the cost.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Both players ＜Draw 1＞.
//! [Security] (none)
//! Q&A: (official Q&A site down — none available)
//!
//! - effect[0]/[1] `[On Play]`+`[When Digivolving]` (the ST20-08 recruit shape): "1 or fewer
//!   Tamers" = the controller's battle-area instances whose TOP card is a Tamer, counted at effect
//!   time. Then `common::play_one_card_from_zones_gated` over hand cards named exactly
//!   [Thomas H. Norstein] (§2-3-1-2 bare bracket, alias-aware `name_is` — ST24-13's dual Tamer is
//!   "also treated as", so it qualifies), free play.
//! - inherited `[When Attacking][Once Per Turn]`: BOTH players ＜Draw 1＞ (mandatory, no pick).

use crate::card_query::catalog::bt25_023 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_023::PLAY_THOMAS_GATE;

/// "1 [Thomas H. Norstein]" — a bare-bracket exact name (alias-aware).
fn is_thomas(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: if you have 1 or fewer Tamers, you may play 1
/// [Thomas H. Norstein] from your hand for free.
fn recruit_thomas(ctx: &ActivationCtx) -> RunResult {
    // "If you have 1 or fewer Tamers" — battle-area instances whose TOP card is a Tamer.
    let tamer_count = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_thomas, &PLAY_THOMAS_GATE)
}

/// Inherited `[When Attacking][Once Per Turn]`: both players ＜Draw 1＞.
fn inherited_both_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::Draw {
            player: ctx.controller ^ 1,
            n: 1,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-023",
    name: "ガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[DATA SQUAD] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["セイバーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Both players ＜Draw 1＞.",
                "【アタック時】[ターン1回]お互いは≪1ドロー≫。",
                "【攻擊時】［每回合1次］雙方《1抽》。",
                "【攻击时】[每回合1次]双方《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Thomas H. Norstein] from your hand without paying the cost.",
                "【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、「トーマ・H・ノルシュタイン」1枚をコストを支払わず登場できる。",
                "【登場時】【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「托馬・H・諾史丁」不需耗費消耗值即可登場。",
                "【登场时】【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“托马・H・诺尔修坦”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| recruit_thomas(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| recruit_thomas(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_both_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static THOMAS: CardDef = CardDef {
        number: "T-THOMAS",
        name: "トーマ・H・ノルシュタイン",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Plainmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] with 1 Tamer on board: the gate is offered, and Thomas is played for free
    // (the memory only pays Gaogamon's own play cost).
    #[test]
    fn on_play_recruits_thomas_with_one_or_fewer_tamers() {
        let reg = Registry::new(vec![&CARD, &THOMAS, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-TAMER"]));
        g.players[0].hand = vec!["BT25-023".into(), "T-THOMAS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-THOMAS")),
            "Thomas was played"
        );
        assert_eq!(c.memory, 8 - 5, "Thomas entered without paying the cost");
    }

    // [When Digivolving] (effect index 1): digivolving into Gaogamon also recruits Thomas.
    #[test]
    fn when_digivolving_recruits_thomas() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &THOMAS, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].battle.push(inst(2, &["T-TAMER"]));
        g.players[0].hand = vec!["BT25-023".into(), "T-THOMAS".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-THOMAS")),
            "Thomas was played"
        );
    }

    // With 2 Tamers already in play the "1 or fewer" gate fails — no prompt at all.
    #[test]
    fn no_recruit_with_two_tamers() {
        let reg = Registry::new(vec![&CARD, &THOMAS, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-TAMER"]));
        g.players[0].battle.push(inst(2, &["T-TAMER"]));
        g.players[0].hand = vec!["BT25-023".into(), "T-THOMAS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("2 Tamers → the recruit gate must not be offered");
            }
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-THOMAS"),
            "Thomas stayed in hand"
        );
    }

    // Inherited [When Attacking][OPT]: both players draw 1; a second attack the same turn does
    // not re-fire the box.
    #[test]
    fn inherited_both_draw_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        // Gaogamon buried under a filler top — its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT25-023", "T-FILL"]));
        g.players[0].battle.push(inst(2, &["BT25-023", "T-FILL"]));
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the attacker's owner drew 1");
        assert_eq!(c.players[1].hand.len(), 1, "the opponent drew 1 too");
        // Second attacker (a DIFFERENT instance) — its own buried copy is a separate source with
        // its own OPT key, so it fires; the first instance's key stays spent.
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the second instance's own box fired once"
        );
    }
}
