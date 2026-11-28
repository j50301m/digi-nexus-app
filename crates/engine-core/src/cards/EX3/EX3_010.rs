//! EX3-010 Paildramon（パイルドラモン） — Digimon / Red·Purple / Lv.5 / DP 8000 / play 8 / Ultimate / Free /
//!   [Dragonkin].
//! Digivolve: Red/Purple Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [DNA Digivolve]0 from red Lv.4 + purple Lv.4.
//! [Effect]
//!   [When Digivolving] When DNA digivolving, you may play 1 [Dinobeemon] from your trash without
//!     paying the cost.
//!   [On Deletion] You may play 1 [Veemon] from your trash without paying the cost.
//! [Inherited]
//!   [Your Turn] While this Digimon has [Imperialdramon] in its name, it gains ＜Security Attack +1＞.
//! [Security] (none)

use crate::card_query::catalog::ex3_010 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_010::DINO_GATE;
use crate::decision::prompt::catalog::ex3_010::VEE_GATE;

fn is_dinobeemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_DINOBEEMON.matches(&d)
}
fn is_veemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_VEEMON.matches(&d)
}

/// `[When Digivolving]`: only when DNA digivolving, optionally free-play 1 [Dinobeemon] from trash.
fn when_dna_digivolving(ctx: &ActivationCtx) -> RunResult {
    if !matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], is_dinobeemon, &DINO_GATE)
}

/// `[On Deletion]`: optionally free-play 1 [Veemon] from trash.
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], is_veemon, &VEE_GATE)
}

/// Inherited `[Your Turn]`: while the host's top name contains "Imperialdramon", ＜Security Attack +1＞.
fn security_attack_while_imperialdramon_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-010",
    name: "パイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Veemon] from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、「ブイモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張「V仔獸」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张“V仔兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] When DNA digivolving, you may play 1 [Dinobeemon] from your trash without paying the cost.",
                "【進化時】ジョグレス進化していたとき、自分のトラッシュから、「ディノビーモン」1枚をコストを支払わずに登場できる。",
                "【進化時】合體進化時，從我方廢卡區中，1張「恐蜂獸」不需耗費消耗值即可登場。",
                "【进化时】当进行了合步进化时，可以从我方的废弃区中，不支付费用登场1张“恐蜂兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_dna_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: security_attack_while_imperialdramon_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PURPLE4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DINOBEEMON: CardDef = CardDef {
        number: "T-DINO",
        name: "ディノビーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An Imperialdramon top so the inherited ＜Security Attack +1＞ persistent keys on the host name.
    static IMPERIALDRAMON: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Digimon whose effect deletes iid 1 (drives the [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] on a DNA digivolve: free-play the trash [Dinobeemon].
    #[test]
    fn dna_digivolve_plays_dinobeemon_from_trash() {
        let reg = Registry::new(vec![&CARD, &RED4, &PURPLE4, &DINOBEEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-R4"])); // red Lv.4 source
        g.players[0].battle.push(inst(2, &["T-P4"])); // purple Lv.4 source
        g.players[0].hand = vec!["EX3-010".into()];
        g.players[0].trash = vec!["T-DINO".into()];
        g.players[0].deck = vec!["T-R4".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DINO")),
            "the trash [Dinobeemon] was free-played on the DNA digivolve"
        );
        assert!(
            c.players[0].trash.iter().all(|x| x != "T-DINO"),
            "Dinobeemon left the trash"
        );
    }

    // [On Deletion]: when Paildramon is deleted, free-play the trash [Veemon].
    #[test]
    fn on_deletion_plays_veemon_from_trash() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX3-010"])); // Paildramon on the field
        g.players[0].battle.push(inst(2, &["T-DEL"])); // deletes iid 1
        g.players[0].trash = vec!["T-VEE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VEE")),
            "the trash [Veemon] was free-played on Paildramon's deletion"
        );
    }

    // Inherited ＜Security Attack +1＞ while the host is named Imperialdramon on your turn.
    #[test]
    fn inherited_security_attack_while_imperialdramon() {
        let reg = Registry::new(vec![&CARD, &IMPERIALDRAMON]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        // Host = Imperialdramon over an EX3-010 digivolution card.
        g.players[0].battle.push(inst(1, &["EX3-010", "T-IMP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "Imperialdramon host gains ＜Security Attack +1＞ (inherited [Your Turn])"
        );
        // Opponent's turn → the [Your Turn] persistent is off.
        let mut g2 = g.clone();
        g2.turn = 1;
        assert!(
            !crate::has_keyword(&g2, &reg, 1, Property::SecurityAttack(1)),
            "[Your Turn] gate: off on the opponent's turn"
        );
    }

    // Inherited negative: a non-Imperialdramon host does NOT gain ＜Security Attack +1＞.
    #[test]
    fn inherited_no_security_attack_without_imperialdramon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        // EX3-010 as its own active top (name "パイルドラモン", not Imperialdramon).
        g.players[0].battle.push(inst(1, &["EX3-010"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "no [Imperialdramon] in the host name ⇒ no ＜Security Attack +1＞"
        );
    }
}
