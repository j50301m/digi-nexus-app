//! BT2-090 Matt Ishida（石田ヤマト） — Purple Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!         [On Play] Return 1 purple Digimon card or purple Option card from your trash to your
//!         hand.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - box1 `[Start of Your Turn]`: `Op::SetMemory{value:3}` gated on `memory_for <= 2` (ST15-14 /
//!   BT1-087 idiom).
//! - box2 `[On Play]`: the trash filter is "purple AND (Digimon OR Option)" — an OR the AND-only
//!   `CardFilter` can't express, so the candidate `(trash_index, card)` list is built by hand and
//!   chosen via `pick_from_cards_prompt`, then `Op::MoveToHand{Trash}` (ST24-12 idiom). Mandatory
//!   "Return 1": auto-noop with no candidate.
//! - `[Security]`: `Op::PlayThisSecurityCard` (the Tamer itself, free; ST4-14 idiom).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_090::RETURN_PICK;

/// "1 purple Digimon card OR purple Option card" — the return-candidate predicate.
fn purple_digimon_or_option(d: LiveCard<'_>) -> bool {
    (d.is_digimon_card() && d.has_color(Color::Purple)) || d.option_has_color(Color::Purple)
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn on_play_return(ctx: &Ctx) -> RunResult {
    // Build (trash_index, card) candidates by hand (the OR predicate is outside CardFilter).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(purple_digimon_or_option))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((idx, _)) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
        .first()
        .and_then(|&j| cands.get(j))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: ctx.controller,
        zone: CardZone::Trash,
        indices: vec![*idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-090",
    name: "石田ヤマト",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Return 1 purple Digimon card or purple Option card from your trash to your hand.",
                "【登場時】自分のトラッシュから、紫のデジモンカードか紫のオプションカード1枚を手札に戻す。",
                "【登場時】從我方廢卡區中，將1張紫色的數碼寶貝卡或紫色的行動卡放回手牌。",
                "【登场时】从我方的废弃区中，将1张紫色数码宝贝卡牌或紫色选项卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_return(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PDIGI: CardDef = CardDef {
        number: "T-PDG",
        name: "PurpleDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static POPT: CardDef = CardDef {
        number: "T-POP",
        name: "PurpleOption",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUEDIG: CardDef = CardDef {
        number: "T-BDG",
        name: "BlueDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn on_play_returns_purple_option_from_trash() {
        let reg = Registry::new(vec![&CARD, &PDIGI, &POPT, &BLUEDIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].hand = vec!["BT2-090".into()];
        // Trash: blue Digimon (NOT a candidate), purple Digimon, purple Option.
        g.players[0].trash = vec!["T-BDG".into(), "T-PDG".into(), "T-POP".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Candidate options exclude the blue Digimon ⇒ option index 1 = the purple Option.
        match e.decision().map(|d| d.kind.selection_kind().clone()) {
            Some(DecisionKind::ChooseCards { options, .. }) => {
                assert_eq!(options, vec!["T-PDG".to_string(), "T-POP".to_string()])
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-POP"),
            "purple Option returned"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BDG"),
            "blue Digimon stays"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PDG"),
            "the unchosen purple Digimon stays"
        );
    }

    #[test]
    fn start_of_turn_sets_memory_to_three_when_low() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 3;
        g.memory = 1; // ≤ 2 ⇒ set to 3
        g.players[0].battle.push(on_field(1, "BT2-090"));
        let mut e = Engine::new(g, &reg);
        // Advance one phase (Unsuspend → Draw); the [Start of Your Turn] fires first.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
    }

    #[test]
    fn security_plays_the_tamer_for_free() {
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-ATK")); // p0 attacker
        g.players[1].security = vec!["BT2-090".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT2-090".to_string()])
        );
        assert!(c.players[1].security.is_empty());
    }
}
