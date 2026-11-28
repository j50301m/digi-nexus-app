//! BT13-106 Odin's Breath（オーディンズブレス） — Option / Yellow / play 5
//! [Effect]
//!   When an effect trashes this card from the security stack, activate this card's [Main] effect.
//!   [Main] 1 of your opponent's Digimon gets -3000 DP until the end of your opponent's turn. Then, if
//!     there're 6 or fewer total cards in both players' security stacks, all of your opponent's Digimon
//!     gain ＜Security Attack -1＞ until the end of your opponent's turn.
//! [Inherited] (none)
//! [Security] [Security] Activate this card's [Main] effect.
//! Q&A: Q2354 the "when an effect trashes this card from security" line fires ONLY on a DIRECT
//!   effect-trash, NOT on reveal/search/look — modelled by `security_effects_on_effect_trash: true`
//!   (the engine runs the `When::Security` body on `Op::TrashSecurityTop`/`TrashThisSecurityCardAt`,
//!   never on a §13 reveal). Q2355 "6 or fewer total" = the sum across BOTH players' security stacks.
//!   Q2356 a -3000 that brings a Digimon to 0 deletes it at the next rule check (engine-handled).
//!
//! `[Main]` and `[Security]` share ONE body; the effect-trash routing reuses it via the head flag.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_106::MINUS_PICK;

/// "6 or fewer total cards in both players' security stacks" (Q2355).
fn total_security(game: Board<'_>) -> usize {
    (0..2usize).map(|__seat| game.security_len(__seat)).sum()
}

fn main_minus3000_then_sec_attack(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::ModifyDp {
                iid,
                delta: -3000,
                duration: until_their_turn_end(ctx),
            }],
            |ctx, _| reduce_security_attack(ctx),
        ));
    }
    reduce_security_attack(ctx)
}

fn reduce_security_attack(ctx: &Ctx) -> RunResult {
    if total_security(ctx.game) > 6 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: Some(Kw::SecurityAttack(-1)),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-106",
    name: "オーディンズブレス",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(5),
    security_effects_on_effect_trash: true,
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
                "[Main] 1 of your opponent's Digimon gets -3000 DP until the end of your opponent's turn. Then, if there're 6 or fewer total cards in both players' security stacks, all of your opponent's Digimon gain ＜Security Attack -1＞ until the end of your opponent's turn.",
                "【メイン】次の相手のターン終了まで、相手のデジモン1体をDP-3000。その後、お互いのセキュリティ合計が6枚以下なら、次の相手のターン終了まで、相手のデジモン全てに≪セキュリティアタック-1≫を与える。",
                "【主要】在下一個對方回合結束前，對方1隻數碼寶貝的DP值-3000。之後，若雙方安全區卡片合計6張以下，在下一個對方回合結束前，造成對方數碼寶貝全體《安全區攻擊-1》。",
                "【主要】直到下个对方的回合结束为止，对方1只数码宝贝的DP-3000。此后，若双方的安防卡牌合计不多于6张，则直到下个对方的回合结束为止，给与对方的所有数码宝贝《安防攻击-1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_minus3000_then_sec_attack(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_minus3000_then_sec_attack(ctx),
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
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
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
    // A helper whose [Main] trashes the top of p0's security via effect (to test the head flag).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-STR",
        name: "Strashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: 1 - ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: -3000 to an opp Digimon, and (≤6 total security) all opp Digimon gain ＜Sec.A -1＞.
    #[test]
    fn main_minus3000_and_security_attack_minus1() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT13-106".into()];
        g.players[0].security = vec!["T-SRC".into(), "T-SRC".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()]; // total 4 ≤ 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "opponent Digimon -3000 DP"
        );
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "all opp Digimon gained ＜Security Attack -1＞"
        );
    }

    // [Main]: more than 6 total security → only the -3000, no ＜Sec.A -1＞.
    #[test]
    fn main_above_6_security_no_sec_attack() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT13-106".into()];
        g.players[0].security = vec!["T-SRC".into(); 5];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into(); 5]; // total 10 > 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "no ＜Security Attack -1＞ above 6 total security"
        );
    }

    // The head flag: an EFFECT trash of this card from security activates its [Main].
    #[test]
    fn effect_trash_from_security_activates_main() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE, &SEC_TRASHER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; p1 trashes p0's security top via effect
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 100;
        g.players[1].battle.push(inst(20, &["T-STR"])); // p1's trasher
        g.players[1].battle.push(inst(10, &["T-FOE"])); // p1's Digimon (target of -3000)
        // p0's security TOP (tail) is Odin's Breath → effect-trashed → its [Main] fires for p0.
        g.players[0].security = vec!["T-SRC".into(), "BT13-106".into()];
        g.players[1].security = vec!["T-FOE".into()]; // total after trash = 1 + 1 = 2 ≤ 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // p0's [Main] picks an opp (p1) Digimon to -3000 → iid 10.
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert_eq!(c.turn, 1);
        assert!(
            !c.players[0].security.iter().any(|x| x == "BT13-106"),
            "Odin's Breath was trashed"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "the [Main] fired from the effect-trash: -3000"
        );
    }
}
