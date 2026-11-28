//! BT2-098 EDEN's Javelin（エデンズジャベリン） — Yellow Option, play cost 6.
//! Effect: [Main] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, 1 of your opponent's
//!         Digimon gets -1000 DP for each card in your hand for the turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_098::DEBUFF_PICK;

fn draw_then_debuff(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| {
            let hand = ctx.game.hand_len(ctx.controller) as i32;
            let Some(iid) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -1000 * hand,
                duration: Duration::ThisTurn,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-098",
    name: "エデンズジャベリン",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(6),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] Trigger ＜Draw 1＞. (Draw 1 card from your deck.) Then, 1 of your opponent's Digimon gets -1000 DP for each card in your hand for the turn.",
                "【メイン】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、このターンの間、自分の手札1枚ごとに、相手のデジモン1体のDPを-1000する。",
                "【主要】《1抽》（從我方的卡組中抽取1張卡片）。之後，在這個回合，我方手牌每持有1張卡片，對方1隻數碼寶貝的DP值-1000。",
                "【主要】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，本回合中，我方每持有1张手牌，对方1只数码宝贝的DP-1000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| draw_then_debuff(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_then_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: hand = {EDEN's Javelin} only (1). Using it removes the option from hand (→ 0), then
    // the ＜Draw 1＞ adds 1 → post-draw hand = 1 ⇒ -1000 on the target. 12000 − 1000 = 11000.
    #[test]
    fn debuff_scales_with_post_draw_hand_size() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        // Hand holds the option PLUS 2 other cards. UseOption removes the option (hand → 2), the
        // draw adds 1 (→ 3) ⇒ -3000.
        g.players[0].hand = vec!["BT2-098".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // a card to draw
        g.players[0].battle.push(on_field(1, "T-SRC")); // §4-22 yellow source
        g.players[1].battle.push(on_field(10, "T-OPP"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[0].hand.len(),
            3,
            "the draw is complete before choosing the DP target"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 3, "2 left after use + 1 drawn");
        assert_eq!(crate::effective_dp(c, &reg, 10), 9000, "12000 − 3×1000");
    }

    // effect[1] [Security]: activates the same draw-then-debuff body from the security stack.
    #[test]
    fn security_activates_draw_then_debuff() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].hand = vec!["T-FILL".into()]; // hand = 1 before the security draw
        g.players[0].deck = vec!["T-FILL".into()]; // a card to draw
        g.players[1].battle.push(on_field(1, "T-OPP"));
        g.players[0].security = vec!["BT2-098".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // hand after draw = 1 (T-FILL) + 1 (drawn) = 2 ⇒ -2000.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            10000,
            "12000 − 2×1000 via [Security]"
        );
    }

    // An empty deck draws nothing — the post-draw hand is the live hand, no phantom +1.
    #[test]
    fn empty_deck_draws_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].hand = vec!["BT2-098".into(), "T-OPP".into()]; // after use: 1 card
        g.players[0].deck = vec![]; // empty ⇒ draw adds nothing
        g.players[0].battle.push(on_field(1, "T-SRC"));
        g.players[1].battle.push(on_field(10, "T-OPP"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        // hand after use = 1, deck empty so no +1 ⇒ -1000. 12000 − 1000 = 11000.
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 11000);
    }
}
