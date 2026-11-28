//! BT8-082 Ophanimon Falldown Mode（オファニモン：フォールダウンモード） — Purple/Yellow Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Fallen Angel], Vaccine.
//! Digivolve: Cost 4 from a Lv.5 [Purple] OR [Yellow]. [Special Digivolution Condition] [Digivolve]
//!            2 from [Ophanimon].
//! Effect: [When Digivolving] If this Digimon has a purple card in its digivolution cards, delete 1
//!         of your opponent's level 4 or lower Digimon. If this Digimon has a yellow card in its
//!         digivolution cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your
//!         security stack.)
//!         [On Deletion] You may play 1 purple or yellow level 4 or lower Digimon card from your
//!         trash without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1761, Q1762, §15-3-4, §2-3-1-2, §8-1-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_082::DELETE_PICK;
use crate::decision::prompt::catalog::bt8_082::PLAY_GATE;
use crate::decision::prompt::catalog::bt8_082::PLAY_PICK;

/// Whether instance `me` has a digivolution card (under the active top) whose PRINTED colours
/// contain `color` — "if this Digimon has a [color] digivolution card" (the BT8-070 helper).
fn has_under_card_color(ctx: &Ctx, me: Iid, color: Color) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| d.printed_colors().contains(&color))
    })
}

/// "1 purple or yellow level 4 or lower Digimon card" — the [On Deletion] play predicate.
fn purple_or_yellow_le4(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && def.printed_level().matches(|l| l <= 4)
        && (def.printed_colors().contains(&Color::Purple)
            || def.printed_colors().contains(&Color::Yellow))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    // "If this Digimon has a PURPLE card in its digivolution cards, delete 1 opp Lv.4-or-lower."
    if has_under_card_color(ctx, me.clone(), Color::Purple)
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_PICK)?
    {
        ops.push(Op::Delete { iid });
    }
    if ops.is_empty() {
        recover_with_yellow_under(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            recover_with_yellow_under(ctx, me)
        }))
    }
}

fn recover_with_yellow_under(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    // "If this Digimon has a YELLOW card in its digivolution cards, ＜Recovery +1 (Deck)＞."
    if has_under_card_color(ctx, me, Color::Yellow) {
        ops.push(Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        });
    }
    Ok(Outcome::Sequence(ops))
}

fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(purple_or_yellow_le4))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let chosen = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
        )?;
        let Some((index, _)) = chosen.first().and_then(|&j| cands.get(j).cloned()) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-082",
    name: "オファニモン：フォールダウンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Oracle line "PurpleYellow 4 from Lv.5" → two single-colour lines (EITHER colour, §8-1-2-1).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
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
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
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
            // [Special Digivolution Condition] [Digivolve] 2 from [Ophanimon] — §2-3-1-2 EXACT name.
            colors: &[],
            level: None,
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("オファニモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    effect_texts: &[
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
                "[When Digivolving] If this Digimon has a purple card in its digivolution cards, delete 1 of your opponent's level 4 or lower Digimon. If this Digimon has a yellow card in its digivolution cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【進化時】このデジモンの進化元に、紫のカードがあるとき、Lv.4以下の相手のデジモン1体を消滅させる。黄のカードがあるとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
                "【進化時】此數碼寶貝的進化元中，有紫色卡片時，消滅對方1隻Lv.4以下的數碼寶貝。有黃色卡片時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【进化时】当此数码宝贝的进化源中存在紫色卡牌时，消灭对方1只等级不高于Lv.4的数码宝贝，当存在黄色卡牌时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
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
                "[On Deletion] You may play 1 purple or yellow level 4 or lower Digimon card from your trash without paying its memory cost.",
                "【消滅時】自分のトラッシュから、紫か黄のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張紫色或黃色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色或黄色数码宝贝卡牌。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [Ophanimon] (the special-condition source) — purple/yellow Lv.5.
    static OPHANIMON: CardDef = CardDef {
        number: "T-OPHA",
        name: "オファニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static PURPLE5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Oppsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PY4: CardDef = CardDef {
        number: "T-PY4",
        name: "PurpleYellowFour",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: a PURPLE under-card → delete 1 opp Lv.4-or-lower (the Lv.6 is not a target).
    // (Digivolving FROM purple Lv.5 [Purplefivemon] leaves a purple under-card.)
    #[test]
    fn purple_under_card_deletes_le4_opponent() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &OPP3, &OPP6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P5"], false)); // purple Lv.5 source
        g.players[0].hand = vec!["BT8-082".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP3"], false)); // Lv.3 → a valid target
        g.players[1].battle.push(inst(11, &["T-OPP6"], false)); // Lv.6 → NOT a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the Lv.3 is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 survived"
        );
    }

    // [When Digivolving]: a YELLOW under-card → ＜Recovery +1 (Deck)＞ (deck top → security).
    // Digivolving via the [Ophanimon] special line (a yellow Lv.5 [Ophanimon]) leaves a yellow under.
    #[test]
    fn yellow_under_card_recovers_one() {
        let reg = Registry::new(vec![&CARD, &OPHANIMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-OPHA"], false)); // [Ophanimon], yellow Lv.5 source
        g.players[0].hand = vec!["BT8-082".into()];
        // deck: 1 §8-1-3 draw + 1 for the recovery top.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].security = vec!["T-FILL".into()]; // start at 1
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // The yellow Lv.5 [Ophanimon] source matches both the printed Yellow-Lv.5 line and
                // the [Ophanimon] special line (distinct costs) → a line choice; pick either (the
                // source is yellow regardless, so a yellow under-card → ＜Recovery +1＞).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ added a security card"
        );
    }

    // [When Digivolving]: a single PURPLE+YELLOW Lv.5 under-card fires BOTH halves (delete + recovery,
    // Q1762). A purple+yellow Lv.5 source satisfies the standard `from Lv.5` line and leaves one
    // 2-colour digivolution card.
    #[test]
    fn purple_yellow_under_fires_both() {
        static PY5: CardDef = CardDef {
            number: "T-PY5",
            name: "PurpleYellowFive",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PY5, &OPP3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PY5"], false)); // purple+yellow Lv.5 source
        g.players[0].hand = vec!["BT8-082".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // draw + recovery top
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"], false));
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "purple half deleted the Lv.3"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "yellow half recovered +1"
        );
    }

    // Printed Top [On Deletion]: deleting the stack lets you play a purple/yellow Lv.4 Digimon from
    // trash for free (Ophanimon FM as the active top → its OWN [On Deletion] is live, scanned Top +
    // Inherited; here it sits on top, so the box fires off its own card).
    #[test]
    fn on_deletion_plays_le4_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &PY4, &ATK, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn; p0's Ophanimon FM is attacked & deleted
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-082"], true)); // 12000 (attacker 14000); §11-2-7-1 suspended to be attackable
        g.players[0].trash = vec!["T-PY4".into()]; // a purple/yellow Lv.4 to play free
        g.players[1].battle.push(inst(10, &["T-ATK"], false)); // 14000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-PY4").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-PY4".to_string()]),
            "the Lv.4 was played from trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-PY4"),
            "it left the trash"
        );
    }
}
