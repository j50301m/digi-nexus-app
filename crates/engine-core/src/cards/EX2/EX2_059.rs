//! EX2-059 Shu-Chong Wong（李小春） — Yellow Tamer, play cost 3.
//! Effect:
//!   [On Play] You may play 1 [Lopmon] from your hand without paying its memory cost.
//!   [Start of Your Turn] If you have 3 or fewer security cards, ＜Draw 1＞.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//! (ja) 【登場時】自分の手札から、「ロップモン」1枚をコストを支払わずに登場できる。
//!      【自分のターン開始時】自分のセキュリティが3枚以下のとき、≪1ドロー≫。
//!      【セキュリティ】このカードをコストを支払わず登場させる。
//!
//! - box0 `[On Play]`: "you may play 1 [Lopmon] from hand without paying its memory cost" →
//!   `play_one_card_from_zones_gated` over `Zone::Hand` (labeled yes/no gate, then mandatory pick).
//! - box1 `[Start of Your Turn]` (`When::StartOf(Phase::Unsuspend)`): ≤ 3 security cards →
//!   `Op::Draw { 1 }`.
//! - box2 `[Security]`: `Op::PlayThisSecurityCard` (the Tamer itself, free; BT2-090 idiom).

use crate::card_query::catalog::ex2_059 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_059::PLAY_LOPMON_GATE;

fn is_lopmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_LOPMON.matches(&d)
}

fn on_play_lopmon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_lopmon, &PLAY_LOPMON_GATE)
}

fn start_of_turn_draw(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.security_len(p) <= 3 {
        return Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX2-059",
    name: "李小春",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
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
                "[Security] Play this card without paying its memory cost.",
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may play 1 [Lopmon] from your hand without paying its memory cost.",
                "【登場時】自分の手札から、「ロップモン」1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中，1張「黑大耳獸」不需耗費消耗值即可登場。",
                "【登场时】可以从我方的手牌中，不支付费用登场1张“垂耳兔兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 3 or fewer security cards, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン開始時】自分のセキュリティが3枚以下のとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合開始時】我方安全區有3張卡片以下時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合开始时】当我方持有的安防卡牌不多于3张时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
                run: |ctx| on_play_lopmon(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn_draw(ctx),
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

    static LOPMON: CardDef = CardDef {
        number: "T-LOP",
        name: "ロップモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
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

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [On Play]: opt in → play the Lopmon from hand for free.
    #[test]
    fn on_play_plays_lopmon_free() {
        let reg = Registry::new(vec![&CARD, &LOPMON]);
        let mut g = base();
        g.players[0].hand = vec!["EX2-059".into(), "T-LOP".into()];
        g.players[0].deck = vec!["T-LOP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LOP")),
            "Lopmon was played to the field for free"
        );
    }

    // "[Lopmon]" is a §2-3-1-2 BARE bracket, so the real BT16-067 "Lopmon (X Antibody)"
    // — whose "(X Antibody)" is part of its printed name, not an ACE-like suffix — is NOT a
    // [Lopmon]. Uses the REAL registry entry, so re-adding its `also_named` turns this red.
    #[test]
    fn lopmon_x_antibody_is_not_a_bare_bracket_lopmon() {
        use crate::cards::card_bt16_067::CARD as LOPMON_X;
        // Engine first, so a re-implanted alias fails HERE (on observable behaviour) instead of
        // short-circuiting on the name assertions below. Same harness as the positive test above,
        // with the X form as the only hand candidate → the [On Play] finds nothing to play.
        let reg = Registry::new(vec![&CARD, &LOPMON_X, &LOPMON]);
        let mut g = base();
        g.players[0].hand = vec!["EX2-059".into(), "BT16-067".into()];
        g.players[0].deck = vec!["T-LOP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle, "no pick was left pending");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT16-067"),
            "the X form stayed in hand — it is not a [Lopmon]"
        );

        assert!(
            !crate::test_name_is(&LOPMON_X, "ロップモン"),
            "exact name does not match"
        );
        assert!(
            crate::test_name_contains(&LOPMON_X, "ロップモン"),
            "but §2-3-1-3 still would"
        );
        assert!(
            !is_lopmon(LiveCard::loose(&LOPMON_X)),
            "the free-play filter rejects it"
        );
        assert!(
            is_lopmon(LiveCard::loose(&LOPMON)),
            "a plain [Lopmon] still qualifies"
        );
    }

    // [Start of Your Turn]: ≤3 security → draw 1.
    #[test]
    fn start_of_turn_draws_with_few_security() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = base();
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.players[0].battle.push(on_field(1, "EX2-059"));
        g.players[0].security = vec!["T-FILL".into(); 3]; // ≤ 3
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            before + 1,
            "drew 1 with ≤3 security"
        );
    }

    // [Start of Your Turn]: more than 3 security → no draw.
    #[test]
    fn start_of_turn_no_draw_with_four_security() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = base();
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.players[0].battle.push(on_field(1, "EX2-059"));
        g.players[0].security = vec!["T-FILL".into(); 4]; // > 3
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            before,
            "no draw over 3 security"
        );
    }

    // [Security]: a checked Shu-Chong Wong is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = base();
        g.turn = 1;
        g.turn_count = 3;
        g.memory = -3; // p1's turn: keep memory on the turn player's side so the attack is legal
        g.players[1].battle.push(on_field(1, "T-FILL")); // attacker
        g.players[0].security = vec!["EX2-059".into()];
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
                .any(|i| i.stack() == vec!["EX2-059".to_string()]),
            "Shu-Chong Wong entered the field as a Tamer from security"
        );
    }
}
