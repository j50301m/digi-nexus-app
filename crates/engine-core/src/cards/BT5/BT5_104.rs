//! BT5-104 Catastrophe Cannon（カタストロフィーカノン） — Black Option, play cost 4.
//! Effect: [Main] Trigger ＜De-Digivolve 2＞ on 1 of your opponent's Digimon. Then, if you have a
//!           [Diaboromon] in play, you may play 1 [Diaboromon] Token without paying its memory cost.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - the `[Main]` body (shared with `[Security]`): ＜De-Digivolve 2＞ on a chosen opponent Digimon
//!   (`Op::DeDigivolve { max: 2 }`). Then — INDEPENDENT (Q1377: the token clause works even with no
//!   De-Digivolve target) — if you control a [Diaboromon] (`name_contains("ディアボロモン")`; a token
//!   counts, Q1378), you MAY play a [Diaboromon] Token for free (`Op::CreateToken`). Single optional
//!   "you may" → labeled yes/no gate.

use crate::card_query::catalog::bt5_104 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_104::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt5_104::TOKEN_GATE;

fn main_body(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // ＜De-Digivolve 2＞ on 1 opponent Digimon.
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 2,
        });
    }
    if ops.is_empty() {
        maybe_play_token(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| maybe_play_token(ctx)))
    }
}

fn maybe_play_token(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // INDEPENDENT (Q1377): if you control a [Diaboromon] (token counts, Q1378), optionally play a token.
    let has_diaboromon = !ctx
        .all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_DIABOROMON))
        .is_empty();
    if has_diaboromon && ctx.pick_yesno_prompt(&TOKEN_GATE)? {
        ops.push(Op::CreateToken {
            player: ctx.controller,
            token: "BT2-Diaboromon-Token".to_string(),
            count: 1,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-104",
    name: "カタストロフィーカノン",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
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
                "[Main] Trigger ＜De-Digivolve 2＞ on 1 of your opponent's Digimon. (Trash up to 2 cards from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.) Then, if you have a [Diaboromon] in play, you may play 1 [Diaboromon] Token without paying its memory cost. (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP, and are Mega form, Unidentified type, and Unknown attribute.)",
                "【メイン】相手のデジモン1体を≪退化2≫（相手のデジモンに重ねられたカードを、上から2枚まで破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。その後、自分の「ディアボロモン」がいるとき、「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。",
                "【主要】將對方1隻數碼寶貝《退化2》（從最上面開始廢除對方至多2張疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法繼續廢除）。之後，場上存在我方的「超惡魔獸」時，使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【主要】将对方的1只数码宝贝《退化2》（丢弃重叠在对方数码宝贝最上方的最多2张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。此后，当我方的场上存在“超恶魔兽”时，可以不支付费用登场1张“超恶魔兽”（数码宝贝・费用14・Lv.6・白・究极体・不明・种族不明・DP3000）的替代卡。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt2_diaboromon_token::CARD as TOKEN;

    static DIABOROMON: CardDef = CardDef {
        number: "T-DIAB",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5), // Lv.5 top — so ＜De-Digivolve 2＞ may peel two cards (Lv.5 then Lv.4)
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box1: De-Digivolve 2 on an opponent, then (Diaboromon present) play a token.
    #[test]
    fn dedigivolve_then_token() {
        for play_token in [true, false] {
            let reg = Registry::new(vec![&CARD, &DIABOROMON, &OPP, &OPP4, &OPP3, &TOKEN]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 4;
            g.next_iid = 50;
            g.players[0].battle.push(on_field(1, "T-DIAB")); // a Diaboromon in play
            g.players[0].hand = vec!["BT5-104".into()];
            // Opponent: Lv.5 top over Lv.4 over a Lv.3 base — ＜De-Digivolve 2＞ peels the Lv.5 & Lv.4,
            // then stops at the Lv.3 base (§16-12: can't trash from a level-3-or-lower top card).
            g.players[1]
                .battle
                .push(stack_of(10, &["T-O3", "T-O4", "T-OPP"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            while r == StepResult::AwaitDecision {
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        assert_eq!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .unwrap()
                                .stack(),
                            vec!["T-O3".to_string()]
                        );
                        e.answer_choice(Answer::Bool(play_token)) // play the token
                    }
                    // §16-12: declare the full peel (what the engine used to do on its own).
                    DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            let c = e.committed();
            // ＜De-Digivolve 2＞ trashed the Lv.5 + Lv.4 from the TOP, stopping at the Lv.3 base.
            let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
            assert_eq!(
                opp.stack(),
                vec!["T-O3".to_string()],
                "De-Digivolve 2 peeled down to the Lv.3 base"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("BT2-Diaboromon-Token")),
                play_token,
                "the optional token choice is respected"
            );
        }
    }

    // box #1 [Security]: activates the [Main] body from a security check — ＜De-Digivolve 2＞ on the
    // attacker (no Diaboromon present, so the token clause is skipped).
    #[test]
    fn security_activates_main_body() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[1]
            .battle
            .push(stack_of(10, &["T-O3", "T-O4", "T-OPP"])); // the attacker (Lv.5 top over Lv.4/Lv.3)
        g.players[0].security = vec!["BT5-104".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-O3".to_string()],
            "De-Digivolve 2 (from the security-triggered [Main] body) peeled to the Lv.3 base"
        );
    }
}
