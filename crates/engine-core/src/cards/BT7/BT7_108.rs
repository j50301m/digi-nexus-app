//! BT7-108 Schwarz Lehrsatz（シュバルツ・レールザッツ） — Purple Option, play cost 6.
//! Effect: [Main] For each Digimon with [Hybrid] in its traits and each Tamer you have in play,
//!         delete 1 of your opponent's level 5 or lower Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]` (`When::Main`/`When::Security`, one body): N = (your battle-area Digimon with [Hybrid]
//!   in their TRAITS) + (your Tamers in play). Q1675: the count is the TOTAL of the two groups (NOT
//!   pairs) — e.g. 2 [Hybrid] Digimon + 1 Tamer ⇒ N = 3. Then delete N opponent level-5-or-lower
//!   Digimon: no "may", so §15-1-5 makes it mandatory and §1-3-2 asks for as many as possible — a
//!   labeled pick forced at `min(N, candidates)`. [Hybrid] here is the TRAIT STRING
//!   (`base_traits`), distinct from `Form::Hybrid`. N == 0 or no candidate ⇒ no-op.
//! - `[Security]`: activates the same `[Main]`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_108::DELETE_PICK;

/// N = (your [Hybrid]-trait battle Digimon) + (your Tamers in play). Q1675: total of both groups.
fn delete_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_tamer()
                    || (d.is_digimon()
                        && crate::card_query::catalog::bt7_108::TRAIT_EXACT_1.matches(&d))
            })
        })
        .count()
}

fn schwarz_lehrsatz(ctx: &Ctx) -> RunResult {
    let n = delete_count(ctx);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_level(5));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let cap = n.min(cands.len()) as u8;
    // "delete 1 per …" carries no "may": §15-1-5 mandatory, §1-3-2 as many as possible — a forced
    // `cap`-target pick, not an "up to".
    let picks = ctx.pick_from_iids_prompt(cands, cap, cap, &DELETE_PICK)?;
    let ops: Vec<Op> = Simultaneous::Delete { targets: picks }.into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT7-108",
    name: "シュバルツ・レールザッツ",
    card_type: CardType::Option,
    colors: &[Color::Purple],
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
                "[Main] For each Digimon with [Hybrid] in its traits and each Tamer you have in play, delete 1 of your opponent's level 5 or lower Digimon.",
                "【メイン】特徴に「ハイブリッド体」を持つ自分のデジモンと自分のテイマー1体ごとに、Lv.5以下の相手のデジモン1体を消滅させる。",
                "【主要】 我方每有1隻擁有「混合體」特徵的數碼寶貝和每有1隻馴獸師，消滅對方1隻Lv.5以下的數碼寶貝。",
                "【主要】我方场上每存在1只拥有“混合体”特征的数码宝贝和驯兽师，消灭对方1只等级不高于Lv.5的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| schwarz_lehrsatz(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| schwarz_lehrsatz(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple [Hybrid]-trait Digimon — §4-22 source + counts toward N.
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // A purple Tamer — counts toward N (also a §4-22 source).
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain purple Digimon — a §4-22 source but does NOT count (no [Hybrid] trait, not a Tamer).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1675: 2 [Hybrid] Digimon + 1 Tamer = N=3 → delete 3 opponent Lv.5-or-lower Digimon
    // (the Lv.6 foe is not a candidate).
    #[test]
    fn deletes_total_of_hybrid_and_tamer_count() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &TAMER, &PLAIN, &FOE5, &FOE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-108".into()];
        g.players[0].battle.push(inst(1, &["T-HYB"])); // [Hybrid] #1
        g.players[0].battle.push(inst(2, &["T-HYB"])); // [Hybrid] #2
        g.players[0].battle.push(inst(3, &["T-TAM"])); // Tamer
        g.players[0].battle.push(inst(4, &["T-PLN"])); // plain — does NOT count
        g.players[1].battle.push(inst(10, &["T-F5"]));
        g.players[1].battle.push(inst(11, &["T-F5"]));
        g.players[1].battle.push(inst(12, &["T-F5"]));
        g.players[1].battle.push(inst(13, &["T-F6"])); // Lv.6 — not a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, max, .. } => {
                    assert_eq!(max, 3, "N = 2 Hybrid + 1 Tamer = 3");
                    assert!(
                        options.contains(&10) && options.contains(&11) && options.contains(&12)
                    );
                    assert!(!options.contains(&13), "Lv.6 foe excluded");
                    e.answer_choice(Answer::Iids(vec![10, 11, 12]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 11));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 12));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 13),
            "Lv.6 survives"
        );
    }

    // [Security]: activates the same [Main] (here defender has 1 Tamer → N=1, delete 1 ≤5 foe).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FOE5]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-F5"])); // p1 attacker (also p1's Lv.5 → a ≤5 target)
        g.players[0].battle.push(inst(2, &["T-TAM"])); // defender's Tamer → N=1
        g.players[0].security = vec!["BT7-108".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "[Security] deleted the opponent's ≤5 Digimon"
        );
    }
}
