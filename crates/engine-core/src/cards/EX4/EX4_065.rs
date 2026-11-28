//! EX4-065 Trident Gaia（トライデントガイア） — Option / Red / play cost 8.
//! [Effect]
//!   [Main] Delete 1 of your opponent's Digimon with the highest DP. If a Digimon with 13000 DP or
//!     more is deleted by this effect, trash the top card of your opponent's security stack.
//! [Security] [Security] Activate this card's [Main] effect.
//! (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_065::DELETE_PICK;

fn trident_gaia(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    let max = CardNumber::highest(ids.iter().map(|i| ctx.dp(i)));
    if !max.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon
    }
    let tied: Vec<Iid> = ids.iter().filter(|&i| ctx.dp(i) == max).cloned().collect();
    let target = match tied.as_slice() {
        [only] => only.clone(),
        _ => match ctx
            .pick_from_iids_prompt(tied, 1, 1, &DELETE_PICK)?
            .into_iter()
            .next()
        {
            Some(t) => t,
            None => return Ok(Outcome::Nothing),
        },
    };
    // "If a Digimon with 13000 DP or more is deleted by this effect" — the chosen max DP, AND the
    // target must have actually been deleted.
    Ok(Outcome::then_sequence(
        vec![Op::Delete {
            iid: target.clone(),
        }],
        move |_ctx, applied| {
            Ok(if max >= 13000 && applied.deleted(target) {
                Outcome::Sequence(vec![Op::TrashSecurityTop { player: opp, n: 1 }])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-065",
    name: "トライデントガイア",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(8),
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
                "[Main] Delete 1 of your opponent's Digimon with the highest DP. If a Digimon with 13000 DP or more is deleted by this effect, trash the top card of your opponent's security stack.",
                "【メイン】最もDPの高い相手のデジモン1体を消滅させる。この効果でDP13000以上のデジモンを消滅させたなら、相手のセキュリティを上から1枚破棄する。",
                "【主要】消滅對方1隻DP值最高的數碼寶貝。若以此效果消滅DP值13000以上的數碼寶貝，從對方安全區最上面廢除1張卡片。",
                "【主要】消灭对方1只DP最高的数码宝贝。若通过此效果消灭了DP13000或更高的数码宝贝，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trident_gaia(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trident_gaia(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RSRC: CardDef = CardDef {
        number: "T-RSRC",
        name: "RedSource",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: deletes the highest-DP (14000 ≥ 13000) opponent Digimon and trashes their top security.
    // [Security] (effect index 1): the checked Option runs the same [Main] body — deleting the
    // opponent's highest-DP Digimon (14000 ≥ 13000, so their top security card burns too).
    #[test]
    fn security_runs_the_main_body() {
        let reg = Registry::new(vec![&CARD, &RSRC, &BIG, &SMALL, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, "T-BIG")); // 14000 attacker — the highest DP
        g.players[1].battle.push(inst(10, "T-SMALL")); // 5000
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-065".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the highest-DP opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 5000 one stayed"
        );
        assert!(
            c.players[1].security.is_empty(),
            "≥13000 was deleted → their top security card was trashed too"
        );
    }

    #[test]
    fn deletes_highest_dp_and_trashes_security() {
        let reg = Registry::new(vec![&CARD, &RSRC, &BIG, &SMALL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-065".into()];
        g.players[0].battle.push(inst(1, "T-RSRC")); // red source (colour req)
        g.players[1].battle.push(inst(10, "T-BIG")); // 14000 — highest
        g.players[1].battle.push(inst(11, "T-SMALL")); // 5000
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the highest-DP Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 5000 survives"
        );
        assert!(
            c.players[1].security.is_empty(),
            "≥13000 → the top security card was trashed"
        );
    }

    // The ≥13000 highest-DP target can't be deleted by effects — it is chosen (forced),
    // survives, and "if a Digimon with 13000 DP or more IS deleted" reads false ⇒ NO security trash.
    #[test]
    fn a_surviving_13000_target_trashes_no_security() {
        static IMMBIG: CardDef = CardDef {
            number: "T-IMMBIG",
            name: "Immunebigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(14000),
            play_cost: CardNumber::new(14),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RSRC, &IMMBIG, &SMALL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-065".into()];
        g.players[0].battle.push(inst(1, "T-RSRC"));
        g.players[1].battle.push(inst(10, "T-IMMBIG")); // 14000 — highest, immune
        g.players[1].battle.push(inst(11, "T-SMALL")); // 5000
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle,
            "a single highest is auto-taken"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune highest-DP Digimon survives"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "nothing ≥13000 was DELETED ⇒ security untouched"
        );
    }

    // A highest-DP below 13000 deletes the Digimon but does NOT trash security.
    #[test]
    fn below_13000_no_security_trash() {
        let reg = Registry::new(vec![&CARD, &RSRC, &SMALL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-065".into()];
        g.players[0].battle.push(inst(1, "T-RSRC"));
        g.players[1].battle.push(inst(11, "T-SMALL")); // 5000 — sole (auto-picked)
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Digimon was deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "<13000 → security untouched"
        );
    }
}
