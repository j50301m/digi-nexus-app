//! BT6-095 Happy Bullet Showering（ハッピーバレットシャワリング） — Red Option, play cost 7.
//! Effect: If you have a Digimon with [Three Musketeers] in its type in play, you may use this
//!         Option card without meeting its color requirements.
//!         [Main] Delete all of your opponent's Digimon with the lowest DP.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]` / `[Security]` (shared body): find the MINIMUM effective DP among the opponent's field
//!   Digimon, then delete EVERY opponent Digimon tied at that minimum (Q1482: all ties are deleted;
//!   mandatory, no pick). The DP is read once on the pre-op board (the pure-run snapshot).
//!
//! References: Q1481, §4-22.

use crate::cards::prelude::*;

/// A card with the [Three Musketeers] trait (the §A7 rule-trait view).
fn three_musketeers(def: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt6_095::TRAIT_EXACT_1.matches(&def)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    // "a Digimon with [Three Musketeers] in its type in play" — a field Digimon top with the trait.
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        three_musketeers(d)
    })
}

fn delete_lowest_dp(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    // The minimum EFFECTIVE DP among the opponent's field Digimon (§2-5).
    let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
    if !min_dp.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon
    }
    // Delete EVERY opponent Digimon at that minimum (Q1482 — all ties).
    let ops = Simultaneous::Delete {
        targets: opps
            .into_iter()
            .filter(|iid| ctx.dp(iid) == min_dp)
            .collect(),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT6-095",
    name: "ハッピーバレットシャワリング",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(7),
    color_waiver: Some(waiver),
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
                "[Main] Delete all of your opponent's Digimon with the lowest DP.",
                "【メイン】最もDPの低い相手のデジモン全てを消滅させる。",
                "【主要】消滅對方全數DP值最低的數碼寶貝。",
                "【主要】消灭对方所有DP最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_lowest_dp(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest_dp(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MUSKETEER: CardDef = CardDef {
        number: "T-MUSK",
        name: "Musketmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black], // NOT red — only the waiver lets the red option be used
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1481: a [Three Musketeers] Digimon (even non-red) waives the red colour requirement.
    #[test]
    fn waiver_lets_red_option_be_used_with_musketeer() {
        let reg = Registry::new(vec![&CARD, &MUSKETEER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-MUSK"])); // black [Three Musketeers]
        g.players[0].hand = vec!["BT6-095".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    // No red and no [Three Musketeers] → the red option is unusable.
    #[test]
    fn no_red_no_musketeer_means_unusable() {
        let reg = Registry::new(vec![&CARD, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-LOW"])); // blue, no trait
        g.players[0].hand = vec!["BT6-095".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    // effect[1] [Security]: activates the same delete-lowest-DP body off a security check —
    // deletes the attacker (the defender's sole opponent Digimon, so trivially the minimum).
    #[test]
    fn security_deletes_the_attacker() {
        let reg = Registry::new(vec![&CARD, &LOW]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-LOW"]));
        g.players[0].security = vec!["BT6-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker was deleted via [Security]"
        );
    }

    // [Main]: Q1482 — delete ALL opponent Digimon tied at the lowest DP (no pick).
    #[test]
    fn main_deletes_all_lowest_dp_ties() {
        let reg = Registry::new(vec![&CARD, &MUSKETEER, &LOW, &HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-MUSK"])); // waiver source
        g.players[0].hand = vec!["BT6-095".into()];
        g.players[1].battle.push(stack_of(20, &["T-LOW"])); // 2000 (tied lowest)
        g.players[1].battle.push(stack_of(21, &["T-LOW"])); // 2000 (tied lowest)
        g.players[1].battle.push(stack_of(22, &["T-HIGH"])); // 11000 (survives)
        let mut e = Engine::new(g, &reg);
        // No pick — the deletion is mandatory and resolves to Idle.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "lowest-DP tie deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "lowest-DP tie deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 22),
            "the high-DP survives"
        );
    }
}
