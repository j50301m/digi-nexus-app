//! BT15-076 Myotismon ACE（ヴァンデモンACE） — Digimon / Purple / Lv.5 / DP 8000 / play 5 / digivolve Purple 3 from
//!   Lv.4 / Ultimate / Virus / [Undead].
//! Effect: {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card
//!           without paying the cost.)
//!         ＜Blocker＞
//!         [On Play] [When Digivolving] You may play 1 purple level 3 Digimon card or 1 purple Tamer
//!           card from your trash without paying the cost.
//!         [Special Rule] ＜Overflow (-3)＞ (As this card moves from the battle area or under a card to
//!           another area, lose 3 memory.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_076::PLAY_GATE;

/// "a purple level 3 Digimon card OR a purple Tamer card" — the play-from-trash filter.
fn purple_lv3_digimon_or_purple_tamer(d: LiveCard<'_>) -> bool {
    let purple = d.printed_colors().contains(&Color::Purple);
    purple
        && match d.printed_card_type() {
            CardType::Digimon => d.printed_level().equal_to(3),
            CardType::Tamer => true,
            _ => false,
        }
}

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT15-076");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

fn play_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        purple_lv3_digimon_or_purple_tamer,
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT15-076",
    name: "ヴァンデモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "Myotismon" too.
    also_named: &["ヴァンデモン"],
    properties: &[
        Property::Blocker,
        Property::BlastDigivolve,
        Property::Overflow(3),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 purple level 3 Digimon card or 1 purple Tamer card from your trash without paying the cost.",
                "【登場時】【進化時】自分のトラッシュから、紫のLv.3のデジモンカードか紫のテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方廢卡區中，1張紫色Lv.3的數碼寶貝卡或紫色馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌或1张紫色驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Purpletamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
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

    #[test]
    fn icons_and_alias() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(3)));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(crate::test_name_is(&CARD, "ヴァンデモン"));
        assert!(crate::test_name_is(&CARD, "ヴァンデモンACE"));
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: a legal source blast-digivolves into Myotismon ACE for free.
    #[test]
    fn blast_digivolve_into_self_for_free() {
        let reg = Registry::new(vec![&CARD, &PURPLE4, &PURPLE3]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window is open during their attack
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // on the opponent's side
        g.next_iid = 30;
        // p0 has a purple Lv.4 (a legal Blast Digivolve source) and Myotismon ACE in hand.
        g.players[0].battle.push(inst(1, &["T-P4"]));
        g.players[0].hand = vec!["BT15-076".into()];
        g.players[0].deck = vec!["T-P3".into(); 2];
        // p1 attacks the player → the counter window opens for p0.
        g.players[1].battle.push(inst(10, &["T-P4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut blasted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1])) // blast source
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the play-from-trash
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(blasted, "the blast source pick was offered");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT15-076"),
            "blast-digivolved into Myotismon ACE"
        );
    }

    // [On Play]: play a purple Lv.3 Digimon from trash for free.
    #[test]
    fn on_play_plays_purple_lv3_from_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-076".into()];
        g.players[0].trash = vec!["T-R3".into(), "T-P3".into()]; // a red Lv.3 (no) + a purple Lv.3 (yes)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the play
                DecisionKind::ChooseCards { options, .. } => {
                    // only the purple Lv.3 is offered.
                    assert!(
                        options.iter().any(|c| c == "T-P3") && !options.iter().any(|c| c == "T-R3")
                    );
                    e.answer_choice(Answer::Indices(vec![
                        options.iter().position(|c| c == "T-P3").unwrap(),
                    ]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "the purple Lv.3 was played from the trash for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-P3"),
            "left the trash"
        );
    }

    // [On Play]: a purple Tamer in trash is also a valid play.
    #[test]
    fn on_play_plays_purple_tamer_from_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-076".into()];
        g.players[0].trash = vec!["T-PT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PT")),
            "the purple Tamer was played from the trash for free"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: play a purple Lv.3 Digimon from trash for free, fired by digivolving.
    #[test]
    fn when_digivolving_plays_purple_lv3_from_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &RED3, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT15-076".into()];
        g.players[0].deck = vec!["T-S4".into(); 2]; // §8-1-3 draw
        g.players[0].trash = vec!["T-R3".into(), "T-P3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let i = options.iter().position(|c| c == "T-P3").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![i]))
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "the purple Lv.3 was played from the trash for free via [When Digivolving]"
        );
    }

    // ＜Overflow (-3)＞: leaving the field loses 3 memory.
    #[test]
    fn overflow_loses_3_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        let mut myo = inst(1, &["BT15-076"]);
        myo.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-8000),
            crate::DurationData::ThisTurn, // 0 DP → rule-check deletion (a field leave)
        ));
        g.players[0].battle.push(myo);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Myotismon ACE left (0 DP)"
        );
        assert_eq!(c.memory, 5 - 3, "Overflow(-3): lost 3 memory");
    }
}
