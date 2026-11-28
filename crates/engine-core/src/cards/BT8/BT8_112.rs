//! BT8-112 Imperialdramon Paladin Mode（インペリアルドラモン：パラディンモード） — White Digimon, Lv.7, DP 16000, play cost 15, Mega,
//! [Ancient Holy Warrior], Vaccine.
//! Digivolve: Blue/Green Lv.6: Cost 7.
//! Effect: When one of your Digimon would digivolve into this card in your hand, you may return 1
//!         white level 7 Digimon card from your trash to the bottom of your deck to reduce the
//!         digivolution cost by 4.
//!         [When Digivolving][When Attacking] You may return 1 2-color card from this Digimon's
//!         digivolution cards to the bottom of its owner's deck to trash all of the digivolution
//!         cards of 1 of your opponent's Digimon. Then, return all of your opponent's Digimon with
//!         no digivolution cards to the bottom of their owners' decks in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q2843, §15-7, §15-7-5, §15-8-3-7, §16-10.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_112::REDUCE_GATE;
use crate::decision::prompt::catalog::bt8_112::REDUCE_PICK;
use crate::decision::prompt::catalog::bt8_112::RETURN_UNDER_GATE;
use crate::decision::prompt::catalog::bt8_112::RETURN_UNDER_PICK;
use crate::decision::prompt::catalog::bt8_112::TRASH_TARGET_PICK;

/// "a white level 7 Digimon card" — the M8a trash-return candidate.
fn white_lv7_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(7)
        && d.printed_colors().contains(&Color::White)
}

// M8a: "when one of your Digimon would digivolve into THIS card in your hand, you may return 1 white
// Lv.7 Digimon card from your trash to the deck bottom to reduce the digivolution cost by 4."
static WOULD_DIGIVOLVE_REDUCE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&REDUCE_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        opponent: false,
        accept: white_lv7_digimon,
        count: CostCardCount::Exact(1),
        position: CostPlacementPosition::Bottom,
        prompt: &REDUCE_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(4)),
});

// M8b: [When Digivolving][When Attacking] — return a 2-color under-card to the deck bottom to trash
// all digivolution cards of 1 opponent Digimon; then return all opponent Digimon with no
// digivolution cards to the deck bottom.
static DIGIVOLVE_OR_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_UNDER_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| d.printed_colors().len() >= 2,
        prompt: &RETURN_UNDER_PICK,
        to_deck_bottom: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // "to trash all of the digivolution cards of 1 of your opponent's Digimon".
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_TARGET_PICK)?
        else {
            // Ruling 61 / Q2843: "Then," is its own processing — with nothing to strip it
            // still runs (and reads the board as it stands).
            return bounce_all_bare(ctx);
        };
        // `count: u8::MAX` keeps the top and trims every under-card.
        Ok(Outcome::then_sequence(
            vec![Op::TrashBottomDigivolution {
                iid: target,
                count: Declared::All,
            }],
            // §15-8-3-7: "no digivolution cards" is read on the POST-strip board.
            |ctx, _applied| bounce_all_bare(ctx),
        ))
    }),
});

/// "Then, return all of your opponent's Digimon with no digivolution cards to the bottom of their
/// owners' decks" — "no digivolution cards" is read on the board as it stands after the strip.
fn bounce_all_bare(ctx: &Ctx) -> RunResult {
    let ops: Vec<Op> = Simultaneous::ReturnToDeck {
        targets: ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| digivolution_card_count(ctx.game, iid) == 0)
            .collect(),
        top: false,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT8-112",
    name: "インペリアルドラモン：パラディンモード",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(15),
    // Oracle "BlueGreen 7 from Lv.6": a 2-colour card's digivolve requirement satisfied by a Lv.6
    // source of EITHER colour (§8-1-2-1 OR — e.g. a blue/green Imperialdramon Dragon/Fighter Mode,
    // but also a mono-blue or mono-green Lv.6), so TWO single-colour lines (the ST10-04 convention;
    // `digivolve_line_ok` ANDs a line's `colors`, so `&[Blue, Green]` would wrongly demand a
    // dual-colour source).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 7,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 7,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_HOLY_WARRIOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving][When Attacking] You may return 1 2-color card from this Digimon's digivolution cards to the bottom of its owner's deck to trash all of the digivolution cards of 1 of your opponent's Digimon. Then, return all of your opponent's Digimon with no digivolution cards to the bottom of their owners' decks in any order.",
                "【進化時】【アタック時】このデジモンの進化元から、2色のカード1枚をデッキの下に戻すことで、相手のデジモン1体の進化元を全て破棄する。その後、進化元を持たない相手のデジモン全てを好きな順番でデッキの下に戻す。",
                "【進化時】【攻擊時】從此數碼寶貝的進化元中，將1張2色的卡片放回卡組下面，並廢除對方1隻數碼寶貝的全部進化元。之後，將對方未持有進化元的數碼寶貝全數依任意順序放回卡組下面。",
                "【进化时】【攻击时】可从此数码宝贝的进化源中，将1张2色卡牌放回到卡组最下方，并丢弃对方1只数码宝贝的所有进化源。此后，将对方所有没有进化源的数码宝贝自选顺序放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When one of your Digimon would digivolve into this card in your hand, you may return 1 white level 7 Digimon card from your trash to the bottom of your deck to reduce the digivolution cost by 4.",
                "自分のデジモンが手札のこのカードに進化するとき、自分のトラッシュから、白のLv.７のデジモンカード1枚をデッキの下に戻すことで、支払う進化コスト-4。",
                "將我方數碼寶貝進化為手牌中這張卡片時，從我方廢卡區中，將1張白色Lv.7的數碼寶貝卡放回卡組下面，並耗費進化消耗值-4。",
                "当我方数码宝贝将要进化成手牌中的此卡牌时，可从我方的废弃区中，将1张Lv.7的白色数码宝贝放回到卡组最下方，并使需支付的进化费用-4。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand_digivolution(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(your_digimon_is_digivolving)),
            stages: &WOULD_DIGIVOLVE_REDUCE_STAGES,
        }),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DIGIVOLVE_OR_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A white Lv.7 Digimon for the M8a trash cost (and a base it digivolves from).
    static WHITE7: CardDef = CardDef {
        number: "T-W7",
        name: "White7mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    // A blue/green Lv.6 base — a valid digivolve source for Imperialdramon PM (the "BlueGreen Lv.6"
    // requirement is OR: a Lv.6 source of EITHER colour qualifies; this one has blue).
    static BLUE6: CardDef = CardDef {
        number: "T-B6",
        name: "BlueGreen6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A 2-color card to sit under Imperialdramon PM (the M8b cost).
    static TWO_COLOR: CardDef = CardDef {
        number: "T-2C",
        name: "TwoColormon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A 1-color under-card (NOT a valid M8b cost).
    static ONE_COLOR: CardDef = CardDef {
        number: "T-1C",
        name: "OneColormon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A MONO-blue Lv.6 base — a valid §8-1-2-1 OR source (blue) that, once under Imperialdramon PM, is
    // NOT a 2-color under-card, so the M8b `[When Digivolving]` box stays dormant (isolates M8a).
    static BLUE6_MONO: CardDef = CardDef {
        number: "T-B6M",
        name: "Blue6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &WHITE7,
            &BLUE6,
            &BLUE6_MONO,
            &TWO_COLOR,
            &ONE_COLOR,
            &OPP,
            &FILLER,
        ])
    }

    // M8a: digivolving a Blue Lv.6 base into Imperialdramon PM (cost 7) — return a white Lv.7 from
    // trash to the deck bottom to reduce the cost by 4 (7 → 3). The returned card lands at deck bottom.
    #[test]
    fn m8a_return_trash_white7_reduces_digivolve_cost_by_4() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        // A MONO-blue Lv.6 base so the under-card is 1-color → M8b stays dormant, isolating M8a.
        g.players[0].battle.push(inst(1, &["T-B6M"]));
        g.players[0].hand = vec!["BT8-112".into()];
        g.players[0].trash = vec!["T-W7".into()]; // a white Lv.7 to return
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw + a known bottom marker
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the M8a reduce cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the white7
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // memory: before − (7 − 4) = before − 3.
        assert_eq!(
            c.memory,
            before - 3,
            "digivolve cost 7 reduced by 4 → paid 3"
        );
        // The white Lv.7 left the trash to the deck BOTTOM (index 0).
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-W7"),
            "white7 left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-W7"),
            "to deck bottom"
        );
        // Imperialdramon PM is now the top of the base's stack.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT8-112"))
        );
    }

    // M8a negative: with no white Lv.7 in the trash, no reduce window is offered (full cost 7 paid).
    #[test]
    fn m8a_no_window_without_white7_in_trash() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        // MONO-blue base → no 2-color under-card → the M8b box stays dormant; with no white7 in trash
        // M8a offers no window either, so the digivolve resolves with no decision at all.
        g.players[0].battle.push(inst(1, &["T-B6M"]));
        g.players[0].hand = vec!["BT8-112".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no white7 ⇒ no reduce offer, no other decision"
        );
        assert_eq!(e.committed().memory, before - 7, "full cost 7 paid");
    }

    // M8b ([When Attacking]): return a 2-color under-card to the deck bottom → trash all digivolution
    // cards of an opponent Digimon → that now-bare Digimon returns to the deck bottom.
    #[test]
    fn m8b_attack_returns_under_card_strips_and_bounces_opponent() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // Imperialdramon PM over a 2-color under-card (stack: [TWO_COLOR, BT8-112]).
        g.players[0].battle.push(inst(1, &["T-2C", "BT8-112"]));
        g.players[0].deck = vec!["T-FILL".into()];
        // An opponent Digimon WITH a digivolution card (stack: [FILLER, OPP]) → after the trash it is
        // bare and bounced.
        g.players[1].battle.push(inst(10, &["T-FILL", "T-OPP"]));
        g.players[1].deck = vec!["T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()]; // so the attack has a security to hit
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay: return the 2-color under-card
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the 2-color card
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // trash target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The 2-color under-card went to p0's deck bottom; Imperialdramon PM is now a single-card stack.
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-2C"),
            "under-card to deck bottom"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["BT8-112".to_string()]),
            "Imperialdramon PM keeps only its top"
        );
        // The opponent Digimon was stripped of its digivolution cards, then bounced to the deck bottom.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the stripped opponent was bounced"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-OPP"),
            "to the deck bottom"
        );
    }

    // The strip on the chosen target is BLOCKED (its stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so it STILL has a digivolution card when the "no
    // digivolution cards" set is read: it is NOT bounced; a genuinely bare opponent Digimon IS.
    #[test]
    fn m8b_blocked_strip_leaves_the_target_on_the_field() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-2C", "BT8-112"]));
        g.players[0].deck = vec!["T-FILL".into()];
        let mut shielded = inst(10, &["T-FILL", "T-OPP"]); // 1 under-card, trash-shielded
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(inst(11, &["T-OPP"])); // genuinely bare
        g.players[1].deck = vec!["T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // strip 10
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let shielded = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the shielded target was NOT bounced");
        assert_eq!(
            shielded.stack().len(),
            2,
            "the strip was blocked — the under-card is still there"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the genuinely bare Digimon was bounced"
        );
        // The cost was still paid (the under-card went to p0's deck bottom).
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-2C"),
            "under-card to deck bottom"
        );
    }

    // M8b negative: with no 2-color under-card, the box does nothing (no decision, opponent untouched).
    #[test]
    fn m8b_no_2color_under_card_does_nothing() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // Imperialdramon PM over a 1-color under-card only.
        g.players[0].battle.push(inst(1, &["T-1C", "BT8-112"]));
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FILL", "T-OPP"]));
        g.players[1].deck = vec!["T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut decisions = 0;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            decisions += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        // No M8b gate (no 2-color under-card); the opponent keeps its Digimon + digivolution card.
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent untouched"
        );
        assert_eq!(decisions, 0, "no M8b decision raised");
    }

    // The "BlueGreen 7 from Lv.6" requirement is OR — two single-colour lines (a Lv.6 source of EITHER
    // colour, §8-1-2-1), each cost 7, NOT one dual-colour AND line.
    #[test]
    fn two_single_colour_digivolve_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Blue][..]);
        assert_eq!(CARD.digivolve[1].colors, &[Color::Green][..]);
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.cost == 7 && r.level == Some(6))
        );
    }

    // §15-7-5 (ruling 99): with a 2-color under-card to return the gate is offered even when the
    // opponent has no Digimon to strip. Opting in really returns the under-card to the deck bottom,
    // the strip half finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_return_gate_is_offered_with_no_opponent_digimon() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        // Imperialdramon PM already on the field over a 2-color under-card; attack the player.
        let mut atk = inst(1, &["T-2C", "BT8-112"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec!["T-FILL".into()]; // nothing on the opponent's board
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&RETURN_UNDER_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_UNDER_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-2C"),
            "the cost really was paid — the 2-color under-card is at the deck bottom"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
