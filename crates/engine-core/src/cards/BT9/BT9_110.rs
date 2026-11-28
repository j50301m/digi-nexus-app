//! BT9-110 X Program（Xプログラム） — White Option, play cost 8.
//! Effect: While you have a Digimon with [Dex] or [DeathX] in its name in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] Delete 1 Digimon without [X Antibody] in its traits. If there are 3 or more Digimon
//!         in play, delete all Digimon without [X Antibody] in their traits instead.
//! Inherited: (none)
//! Security: [Security] Delete 1 of your opponent's Digimon without [X Antibody] in its traits.
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[1] `[Security]`: "delete 1 of YOUR OPPONENT's Digimon without [X Antibody]" — a single
//!   labeled pick over the opponent's non-[X Antibody] Digimon (NOT the [Main]; narrower side + no
//!   mass branch).
//!
//! References: Q1924, Q1925.

use crate::card_query::catalog::bt9_110 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_110::DELETE_ONE;
use crate::decision::prompt::catalog::bt9_110::SEC_DELETE;

/// "a Digimon with [Dex] or [DeathX] in its name" — NAME-contains, alias-aware (§2-3-1-3 / §A7).
fn dex_or_deathx_named(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1)
}

/// `color_waiver`: while you control a [Dex]/[DeathX]-named field Digimon, the white requirement is waived.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        dex_or_deathx_named(d)
    })
}

/// Whether `iid`'s top card has the [X Antibody] TRAIT (`"X-Antibody"`, HYPHEN, §A7 trait view).
fn has_x_antibody(ctx: &Ctx, iid: Iid) -> bool {
    top_card_def(ctx.game, ctx.registry, iid)
        .is_some_and(|d| crate::card_query::catalog::bt9_110::TRAIT_EXACT_1.matches(&d))
}

fn main_x_program(ctx: &Ctx) -> RunResult {
    // Q1924: "3 or more Digimon in play" = the TOTAL field Digimon of BOTH players.
    let all = ctx.all_digimons(Filter::any_digimon());
    let total_in_play = all.len();
    // "without [X Antibody]" — the candidate set (either side).
    let non_x: Vec<Iid> = all
        .into_iter()
        .filter(|iid| !has_x_antibody(ctx, iid.clone()))
        .collect();
    if total_in_play >= 3 {
        // Q1925: MANDATORY-ALL — delete every non-[X Antibody] Digimon (no pick).
        return Ok(Outcome::Sequence(
            Simultaneous::Delete { targets: non_x }.into_ops(),
        ));
    }
    // Fewer than 3 Digimon in play → delete exactly 1 (mandatory if a non-X target exists; a single
    // non-X is auto-forced, multiple ⇒ a labeled pick; empty pool ⇒ no-op).
    let Some(iid) = ctx
        .pick_from_iids_prompt(non_x, 1, 1, &DELETE_ONE)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

fn security_x_program(ctx: &Ctx) -> RunResult {
    // "1 of YOUR OPPONENT's Digimon without [X Antibody]".
    let non_x: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| !has_x_antibody(ctx, iid.clone()))
        .collect();
    let Some(iid) = ctx
        .pick_from_iids_prompt(non_x, 1, 1, &SEC_DELETE)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-110",
    name: "Xプログラム",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(8),
    color_waiver: Some(waiver),
    effect_texts: &[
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
                "[Main] Delete 1 Digimon without [X Antibody] in its traits. If there are 3 or more Digimon in play, delete all Digimon without [X Antibody] in their traits instead.",
                "【メイン】特徴に「X抗体」を持たないデジモン1体を消滅させる。お互いのデジモンが合計3体以上いるとき、代わりに、特徴に「X抗体」を持たないデジモン全てを消滅させる。",
                "【主要】消滅1隻未擁有「X抗體」特徵的數碼寶貝。雙方合計場上存在3隻以上數碼寶貝時，則消滅全數未擁有「X抗體」特徵的數碼寶貝。",
                "【主要】消灭1只没有“X抗体”特征的数码宝贝。当双方场上存在的数码宝贝合计为3只或更多时，改为消灭所有没有“X抗体”特征的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's Digimon without [X Antibody] in its traits.",
                "【セキュリティ】特徴に「X抗体」を持たない相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻未擁有「X抗體」特徵的數碼寶貝。",
                "【安防】消灭对方1只没有“X抗体”特征的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_x_program(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_x_program(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // White so a lone X-Antibody Xantimon also serves as the §4-22 White source for the White Option.
    static XANTI: CardDef = CardDef {
        number: "T-XANTI",
        name: "Xantimon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A [DeathX]-named Digimon (white) — drives the colour waiver.
    static DEATHX: CardDef = CardDef {
        number: "T-DX",
        name: "デクスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A white source satisfies the §4-22 colour requirement when no waiver.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] with ≥3 Digimon in play (Q1924/Q1925): MANDATORY-ALL — deletes every non-[X Antibody]
    // Digimon on BOTH sides, leaving the [X Antibody] one.
    #[test]
    fn main_deletes_all_non_x_when_three_or_more_in_play() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &XANTI, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-SRC")); // white source (colour req), non-X
        g.players[0].battle.push(inst(2, "T-XANTI")); // [X Antibody] → survives
        g.players[1].battle.push(inst(10, "T-PLAIN")); // non-X
        g.players[1].battle.push(inst(11, "T-PLAIN")); // non-X (now ≥3 total in play)
        g.players[0].hand = vec!["BT9-110".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "[X Antibody] Digimon survives"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "own non-X deleted (both sides)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp non-X deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp non-X deleted"
        );
    }

    // [Main] with FEWER than 3 Digimon in play: a single pick of 1 non-[X Antibody] Digimon.
    #[test]
    fn main_deletes_one_when_under_three() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &XANTI, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-XANTI")); // [X Antibody] — not a target
        g.players[1].battle.push(inst(10, "T-PLAIN")); // the only non-X (2 total in play)
        g.players[0].hand = vec!["BT9-110".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&1),
                        "only the non-X is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the non-X Digimon deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "[X Antibody] survives"
        );
    }

    // color_waiver: a [DeathX]-named field Digimon waives the white requirement (no white card present).
    #[test]
    fn color_waiver_allows_use_with_deathx_named() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &DEATHX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-DX")); // DeathXmon → waiver
        g.players[0].hand = vec!["BT9-110".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "a [DeathX]-named Digimon waives the white colour requirement"
        );
    }

    // [Security]: deletes 1 of the OPPONENT's non-[X Antibody] Digimon (own non-X untouched).
    #[test]
    fn security_deletes_one_opponent_non_x() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &XANTI, &SRC]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, "T-SRC")); // p1 attacker
        g.players[0].security = vec!["BT9-110".into()];
        g.players[1].battle.push(inst(10, "T-PLAIN")); // opp non-X → eligible
        g.players[1].battle.push(inst(11, "T-XANTI")); // opp [X Antibody] → not a target
        g.players[0].battle.push(inst(20, "T-PLAIN")); // p0's own non-X → NOT a [Security] target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(
                        !options.contains(&11) && !options.contains(&20),
                        "only opp non-X"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp non-X deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp [X Antibody] survives"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 20),
            "own non-X untouched by [Security]"
        );
    }
}
