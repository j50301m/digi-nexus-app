//! BT15-090 Fox Fire（フォックスファイヤー） — Option / Blue / play 4
//! [Effect]
//!   [Main] Return 1 of your opponent's level 4 or lower Digimon to the hand. If you have a Digimon
//!     with [Gabumon] or [Garurumon] in its name, return 1 of your opponent's Digimon with the lowest
//!     level to the hand instead.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//! Q&A: Q2588 — with a [Gabumon]/[Garurumon] Digimon you DON'T choose freely; you must return the
//!   LOWEST-LEVEL opponent Digimon (the "instead" replaces the ≤Lv.4 branch entirely). Ties → a real
//!   pick among the tied minimum set; an unlevelled opponent Digimon (§2-9) can't be "lowest level".

use crate::card_query::catalog::bt15_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_090::BOUNCE_LE4;
use crate::decision::prompt::catalog::bt15_090::BOUNCE_LOWEST;

/// Whether the controller has a battle-area Digimon with [Gabumon] or [Garurumon] in its name
/// (effective name — honours a card-info override).
fn controls_gabumon_or_garurumon(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
            && (ctx.matches_name(&i.iid(), &query::NAME_CONTAINS_GABUMON)
                || ctx.matches_name(&i.iid(), &query::NAME_CONTAINS_GARURUMON))
    })
}

fn main_bounce(ctx: &Ctx) -> RunResult {
    if controls_gabumon_or_garurumon(ctx) {
        // "return 1 of your opponent's Digimon with the LOWEST level instead" (Q2588: not free choice).
        let min_level = CardNumber::lowest(
            ctx.all_digimons(Filter::opponent_digimon())
                .into_iter()
                .map(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid)
                        .map_or(CardNumber::ABSENT, |d| d.effective_level())
                }),
        );
        let lvl = min_level;
        if !lvl.exists() {
            return Ok(Outcome::Nothing); // no levelled opponent Digimon
        };
        let Some(target) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().min_level(lvl).max_level(lvl),
            false,
            &BOUNCE_LOWEST,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
    } else {
        // "Return 1 of your opponent's level 4 or lower Digimon to the hand."
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &BOUNCE_LE4)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT15-090",
    name: "フォックスファイヤー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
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
                "[Main] Return 1 of your opponent's level 4 or lower Digimon to the hand. If you have a Digimon with [Gabumon] or [Garurumon] in its name, return 1 of your opponent's Digimon with the lowest level to the hand instead.",
                "【メイン】Lv.4以下の相手のデジモン1体を手札に戻す。名称に「ガブモン」/「ガルルモン」を含む自分のデジモンがいるなら、代わりに最もLv.の低い相手のデジモン1体を手札に戻す。",
                "【主要】將對方1隻Lv.4以下的數碼寶貝放回手牌。若場上存在我方名稱包含「加布獸」/「加魯魯獸」的數碼寶貝，則替換成將對方1隻Lv.最低的數碼寶貝放回手牌。",
                "【主要】将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。若我方场上存在名称中包含“加布兽”/“加鲁鲁兽”的数码宝贝，则效果改为将对方1只Lv.最低的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_bounce(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_bounce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GABUMON: CardDef = CardDef {
        number: "T-GABU",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_L3: CardDef = CardDef {
        number: "T-FL3",
        name: "FoeL3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_L4: CardDef = CardDef {
        number: "T-FL4",
        name: "FoeL4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_L6: CardDef = CardDef {
        number: "T-FL6",
        name: "FoeL6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] without a [Gabumon]/[Garurumon]: only the ≤Lv.4 opponent Digimon are legal targets.
    #[test]
    fn bounces_le4_without_gabu_garu() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &FOE_L4, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-B3")); // blue, NOT a Gabumon/Garurumon
        g.players[0].hand = vec!["BT15-090".into()];
        g.players[1].battle.push(inst(10, "T-FL4")); // Lv.4 — legal
        g.players[1].battle.push(inst(11, "T-FL6")); // Lv.6 — NOT legal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤Lv.4 is legal"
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
            "the Lv.4 bounced"
        );
        assert!(!c.players[0].battle.is_empty());
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 survives"
        );
    }

    // [Security]: activate this card's [Main] bounce effect (shares the same handler as [Main]).
    #[test]
    fn security_activates_main_bounce() {
        let reg = Registry::new(vec![&CARD, &FOE_L4, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FL4")); // attacker, Lv.4 — within the ≤4 cap
        g.players[0].security = vec!["BT15-090".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&1), "the ≤Lv.4 attacker is a legal target");
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the [Security] activation bounced the attacker"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-FL4"),
            "it returned to the attacker's hand"
        );
    }

    // [Main] WITH a [Gabumon]: must return the LOWEST-level opponent Digimon (Q2588) — even the Lv.6
    // is not offered when a lower-level Digimon exists; here only the Lv.3 (lowest) is the candidate.
    #[test]
    fn bounces_lowest_level_with_gabumon() {
        let reg = Registry::new(vec![&CARD, &GABUMON, &FOE_L3, &FOE_L4, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-GABU")); // a [Gabumon]
        g.players[0].hand = vec!["BT15-090".into()];
        g.players[1].battle.push(inst(10, "T-FL3")); // Lv.3 (lowest)
        g.players[1].battle.push(inst(11, "T-FL4")); // Lv.4
        g.players[1].battle.push(inst(12, "T-FL6")); // Lv.6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "only the lowest-level (Lv.3) is offered (Q2588)"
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
            "the lowest-level Digimon bounced"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 survives"
        );
    }
}
