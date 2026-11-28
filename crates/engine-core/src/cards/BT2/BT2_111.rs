//! BT2-111 Beelzemon（ベルゼブモン） — Purple Digimon, Lv.6, DP 11000, play cost 12, Ultimate,
//! [Demon Lord] [Seven Great Demon Lords], Virus.
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: While you have 10 or more cards in your trash, your [Impmon] can digivolve into this
//!         card in your hand for a memory cost of 4, ignoring this card's digivolution
//!         requirements.
//!         [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - `conditional_digivolve_from` (N6): the conditional alternate digivolve line printed on THIS
//!   in-hand card — while the controller's trash has ≥10 cards, an [Impmon] source may digivolve
//!   into Beelzemon for cost 4, ignoring its requirements. Scanned in `Sim::digivolve_costs`
//!   (board ctx); the printed Purple Lv.5 cost-4 line stays available independently.
//! - effect[0] `[When Digivolving]`: delete 1 opponent level-4-or-lower Digimon (labeled pick).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_111::DELETE_PICK;

/// N6 condition: "while you have 10 or more cards in your trash".
fn ten_or_more_in_trash(c: &PersistentCtx) -> bool {
    c.game.trash_len(c.controller) >= 10
}

// [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon.
fn when_digivolving_delete(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-111",
    name: "ベルゼブモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        from_name: Some("インプモン"), // bare "[Impmon]" — exact-name (alias-aware)
        from_name_contains: None,
        from_pred: None,
        cost: 4,
        condition: ten_or_more_in_trash,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon.",
            "【進化時】Lv.4以下の相手のデジモン1体を消滅させる。",
            "【進化時】消滅對方1隻Lv.4以下的數碼寶貝。",
            "【进化时】消灭对方1只等级不高于Lv.4的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_delete(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Impmon] (Lv.3) — the conditional digivolve source. NOT a valid printed-line source
    // (the printed line wants Purple Lv.5), so the only way it digivolves into Beelzemon is the
    // N6 conditional line.
    static IMPMON: CardDef = CardDef {
        number: "T-IMP",
        name: "インプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-FOE4",
        name: "Foefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-FOE5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &IMPMON, &FOE4, &FOE5, &FILLER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g
    }

    // N6: with ≥10 cards in the trash, an [Impmon] may digivolve into Beelzemon for cost 4
    // (ignoring the printed Purple Lv.5 requirement). [When Digivolving] then deletes a Lv.4 foe.
    #[test]
    fn impmon_digivolves_into_beelzemon_with_ten_in_trash() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-IMP"])); // the Impmon source
        g.players[0].hand = vec!["BT2-111".into()];
        g.players[0].trash = vec!["T-FILL".into(); 10]; // ≥10 → the conditional line is live
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE4"])); // a Lv.4 foe to delete
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut r = r;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 4, "the conditional cost-4 line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("BT2-111")),
            "Impmon digivolved into Beelzemon"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[When Digivolving] deleted the Lv.4 foe"
        );
    }

    // N6 negative: with FEWER than 10 cards in the trash, the [Impmon] line is unavailable, so
    // the Lv.3 Impmon (which doesn't satisfy the printed Purple Lv.5 line) can't digivolve at all.
    #[test]
    fn impmon_cannot_digivolve_without_ten_in_trash() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-IMP"]));
        g.players[0].hand = vec!["BT2-111".into()];
        g.players[0].trash = vec!["T-FILL".into(); 9]; // < 10 → no conditional line
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        // No legal line → the digivolve is a no-op (Impmon doesn't meet the Purple Lv.5 line).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 10, "nothing paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("T-IMP")),
            "Impmon stayed (no legal digivolve)"
        );
    }
}
