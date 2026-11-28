//! BT19-003 Viximon（ポコモン） — Digimon (Digi-Egg) / Yellow / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [End of Your Turn] [Once Per Turn] Return 1 Option card with [Plug-In] in its name from
//!            your trash to the hand.
//! Security: (none)
//!
//! - Inherited `[End of Your Turn][Once Per Turn]` (`When::EndOfTurn`, `ActiveAt::Inherited`): the
//!   `EndOfTurn` trigger reaches BOTH players, so the `[End of Your Turn]` half guards
//!   `ctx.game.turn() == ctx.controller` (the `end_of_turn_granted_dna` precedent). "Return 1 Option
//!   card with [Plug-In] in its name from your trash to the hand" is MANDATORY-when-payable (JA
//!   「戻す」, no 「できる」 / "may") → a single labeled pick over the matching trash cards (no
//!   yes/no gate); skipped silently when no [Plug-In] Option is in the trash. "in its name" reads the
//!   literal card name (e.g. "Defense Plug-In C"), NOT a trait — distinct from the [Plug-In] trait on
//!   some printings. `Op::MoveToHand { Trash, [idx] }`.

use crate::card_query::catalog::bt19_003 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_003::RETURN_PICK;

/// "Option card with [Plug-In] in its name".
fn plug_in_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && d.matches_option_name(&query::PRINTED_1)
}

fn inherited_end_of_your_turn(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.turn() != p {
        return Ok(Outcome::Nothing); // [End of Your Turn] only
    }
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(plug_in_option))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((trash_idx, _)) = matching.get(pos).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![trash_idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-003",
    name: "ポコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Your Turn] [Once Per Turn]",
            "【自分のターン終了時】[ターンに1回]",
            "【我方回合結束時】［每回合1次］",
            "【我方的回合结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Your Turn] [Once Per Turn] Return 1 Option card with [Plug-In] in its name from your trash to the hand.",
            "【自分のターン終了時】[ターンに1回]自分のトラッシュから、名称に「プラグイン」を含むオプションカード1枚を手札に戻す。",
            "【我方回合結束時】［每回合1次］從我方廢卡區中，將1張名稱包含「外掛程式」的行動卡放回手牌。",
            "【我方的回合结束时】[每回合1次]从我方的废弃区中，将1张名称中包含“插件”的选项卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_end_of_your_turn(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Plug-In] Option (name-matched) — the recall candidate.
    static PLUGIN: CardDef = CardDef {
        number: "T-PLG",
        name: "防御プラグインC",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // An Option WITHOUT [Plug-In] in its name (never a candidate).
    static OTHER_OPT: CardDef = CardDef {
        number: "T-OTH",
        name: "Some Other Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [End of Your Turn]: a [Plug-In] Option in the trash is returned to the hand.
    #[test]
    fn returns_plug_in_option_from_trash() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PLUGIN, &OTHER_OPT]);
        let mut g = Game::new();
        g.turn = 0; // [End of Your Turn] — p0's turn ending
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0; // §6-6-4: turn end is postponed (stays p0), so we can observe the result
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-003", "T-CAR"])); // Viximon buried
        g.players[0].trash = vec!["T-OTH".into(), "T-PLG".into()];
        let mut e = Engine::new(g, &reg);
        // AdvancePhase from Main fires [End of Your Turn].
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLG"),
            "[Plug-In] Option returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-PLG"),
            "left the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OTH"),
            "non-[Plug-In] Option stays"
        );
    }

    // No [Plug-In] Option in the trash → nothing offered.
    #[test]
    fn no_plug_in_does_nothing() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OTHER_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-003", "T-CAR"]));
        g.players[0].trash = vec!["T-OTH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            assert!(
                !matches!(
                    e.decision().expect("d").kind,
                    DecisionKind::ChooseCards { .. }
                ),
                "no recall offered without a [Plug-In] Option"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing returned");
    }
}
