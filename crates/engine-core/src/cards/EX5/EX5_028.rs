//! EX5-028 Kudamon（クダモン） — Digimon / Yellow / Lv.3 / DP 2000 / play 4 / Rookie / Vaccine / [Holy Beast].
//! Digivolve: Yellow Lv.2: Cost 0.
//! [Effect]
//!   [On Play] If there're 6 or fewer total cards in both players' security stacks, you may play 1
//!     yellow Tamer card from your hand without paying the cost.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If there're 6 or fewer total cards in both players' security
//!     stacks, 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//!
//! - effect[0] `[On Play]`: the "≤6 total security" gate reads BOTH players' security stacks LIVE
//!   (`total_security`) — a hard condition on the whole box (if it fails, no offer). When it holds,
//!   "you may play 1 yellow Tamer from hand without paying the cost" = the labeled-gated free play
//!   (`play_one_card_from_zones_gated`, `Zone::Hand`, yellow-Tamer filter).
//! - inherited `[When Attacking][Once Per Turn]`: the same ≤6-total-security gate, then a MANDATORY
//!   pick of 1 opponent Digimon → -2000 DP for the turn (`Op::ModifyDp{ThisTurn}`); skipped when the
//!   opponent has no Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_028::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex5_028::PLAY_GATE;

/// "6 or fewer total cards in BOTH players' security stacks" — read live, out-of-range safe.
fn total_security(ctx: &Ctx) -> usize {
    (0..2usize)
        .map(|__seat| ctx.game.security_len(__seat))
        .sum::<usize>()
}

/// "1 yellow Tamer card" — a Tamer whose printed colours include yellow (a hand card has no
/// field colour modifiers, so printed `colors` is the effective read here).
fn yellow_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Yellow)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    if total_security(ctx) > 6 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], yellow_tamer, &PLAY_GATE)
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if total_security(ctx) > 6 {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -2000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX5-028",
    name: "クダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] If there're 6 or fewer total cards in both players' security stacks, you may play 1 yellow Tamer card from your hand without paying the cost.",
                "【登場時】お互いのセキュリティ合計が6枚以下なら、自分の手札から黄のテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】若雙方安全區卡片合計6張以下，從我方手牌中，1張黃色馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】若双方的安防卡牌合计不多于6张，则可以从我方的手牌中不支付费用登场1张黄色驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If there're 6 or fewer total cards in both players' security stacks, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】［ターンに1回］お互いのセキュリティ合計が6枚以下なら、ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］若雙方安全區卡片合計6張以下，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]若双方的安防卡牌合计不多于6张，则直到回合结束为止，对方1只数码宝贝的DP-2000。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YTAMER: CardDef = CardDef {
        number: "T-YTAMER",
        name: "Yellow Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BTAMER: CardDef = CardDef {
        number: "T-BTAMER",
        name: "Blue Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    // [On Play] with ≤6 total security: the yellow Tamer plays for free (a blue Tamer is not a
    // candidate). 3 + 3 = 6 total ⇒ the gate is offered.
    #[test]
    fn on_play_plays_yellow_tamer_free_when_low_security() {
        let reg = Registry::new(vec![&CARD, &YTAMER, &BTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-028".into(), "T-YTAMER".into(), "T-BTAMER".into()];
        g.players[0].security = vec![sec("T-YTAMER"), sec("T-YTAMER"), sec("T-YTAMER")];
        g.players[1].security = vec![sec("T-BTAMER"), sec("T-BTAMER"), sec("T-BTAMER")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-YTAMER")),
            "the yellow Tamer entered play"
        );
        // Only EX5-028's own hard-play cost (4) was paid; the Tamer was free (paying its cost 3 would
        // leave memory at 5 − 4 − 3 = −2).
        assert_eq!(c.memory, 5 - 4, "the Tamer was played free");
    }

    // [On Play] with 7 total security: the box is silent (no gate offered).
    #[test]
    fn on_play_silent_when_security_over_six() {
        let reg = Registry::new(vec![&CARD, &YTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-028".into(), "T-YTAMER".into()];
        g.players[0].security = vec![sec("T-YTAMER"); 4];
        g.players[1].security = vec![sec("T-YTAMER"); 3]; // 4 + 3 = 7 > 6
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "7 total security ⇒ the [On Play] is silent"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-YTAMER")),
            "no Tamer played"
        );
    }

    // Inherited [When Attacking] with ≤6 total security: debuff 1 opponent Digimon by 2000.
    #[test]
    fn inherited_debuffs_when_low_security() {
        let reg = Registry::new(vec![&CARD, &YTAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Attacker = Champion over Kudamon (Kudamon's inherited box live).
        let mut atk = inst(1, &["EX5-028", "T-FOE"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].security = vec![sec("T-YTAMER"); 2];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        g.players[1].security = vec![sec("T-YTAMER"); 2]; // 2 + 2 = 4 ≤ 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 5),
            3000,
            "5000 − 2000 debuff"
        );
    }
}
